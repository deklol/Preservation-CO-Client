//! Cancellable, bounded account/game transport. No rendering or preview fallback.
use crate::{
    Result,
    crypto::{self, AccountCipher, Cfb},
    packet,
};
use num_bigint::BigUint;
use std::{
    cell::RefCell,
    io::{Read, Write},
    net::{IpAddr, Shutdown, SocketAddr, TcpStream},
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    ConnectingAccount,
    Authenticating,
    ConnectingGame,
    KeyExchange,
    WaitingForCharacter,
    CharacterReceived,
    WaitingForWorld,
    WorldReceived,
}
impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::ConnectingAccount => "Connecting to account server",
            Self::Authenticating => "Authenticating",
            Self::ConnectingGame => "Connecting to game server",
            Self::KeyExchange => "Exchanging game keys",
            Self::WaitingForCharacter => "Waiting for character data",
            Self::CharacterReceived => "Received character data",
            Self::WaitingForWorld => "Synchronizing world entry",
            Self::WorldReceived => "Loading server world assets",
        }
    }
    pub fn progress(self) -> f32 {
        match self {
            Self::ConnectingAccount => 0.05,
            Self::Authenticating => 0.2,
            Self::ConnectingGame => 0.35,
            Self::KeyExchange => 0.5,
            Self::WaitingForCharacter => 0.7,
            Self::CharacterReceived => 0.85,
            Self::WaitingForWorld => 0.9,
            Self::WorldReceived => 0.95,
        }
    }
}
pub enum Event {
    Phase(Phase),
    Character(packet::UserInfo),
    World(packet::World),
    CreationRequired,
    CreationRejected(String),
    CreationAccepted,
    Failed(String),
}
pub struct Login {
    pub target: SocketAddr,
    pub game_override: Option<SocketAddr>,
    packet: [u8; 52],
    creation: Option<crate::creation::Credentials>,
    realm: [u8; 16],
    after_creation: bool,
}
impl Drop for Login {
    fn drop(&mut self) {
        self.packet.fill(0);
    }
}
impl Login {
    pub fn new(
        target: SocketAddr,
        game_override: Option<SocketAddr>,
        realm: &str,
        account: &str,
        password: &str,
    ) -> Result<Self> {
        let account = packet::legacy(account)?;
        let mut password = packet::legacy(password)?;
        let realm = packet::legacy(realm)?;
        if account.is_empty()
            || password.is_empty()
            || realm.is_empty()
            || target.port() == 0
            || game_override.is_some_and(|a| a.port() == 0)
        {
            password.fill(0);
            return Err("Enter an account/password and a valid server endpoint".into());
        }
        let mut secret = [0; 16];
        secret[..password.len()].copy_from_slice(&password);
        password.fill(0);
        let mut bytes = [0; 52];
        bytes[..2].copy_from_slice(&52_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1051_u16.to_le_bytes());
        bytes[4..4 + account.len()].copy_from_slice(&account);
        bytes[20..36].copy_from_slice(&crypto::rc5_encrypt(crypto::PASSWORD_KEY, secret));
        let mut creation = crate::creation::Credentials {
            password: secret,
            ..Default::default()
        };
        creation.account[..account.len()].copy_from_slice(&account);
        secret.fill(0);
        bytes[36..36 + realm.len()].copy_from_slice(&realm);
        let mut realm_field = [0; 16];
        realm_field[..realm.len()].copy_from_slice(&realm);
        Ok(Self {
            target,
            game_override,
            packet: bytes,
            creation: Some(creation),
            realm: realm_field,
            after_creation: false,
        })
    }
    fn after_registration(&self, credentials: &crate::creation::Credentials) -> Self {
        let mut packet = [0; 52];
        packet[..2].copy_from_slice(&52_u16.to_le_bytes());
        packet[2..4].copy_from_slice(&1051_u16.to_le_bytes());
        packet[4..20].copy_from_slice(&credentials.account);
        packet[20..36].copy_from_slice(&crypto::rc5_encrypt(
            crypto::PASSWORD_KEY,
            credentials.password,
        ));
        packet[36..52].copy_from_slice(&self.realm);
        Self {
            target: self.target,
            game_override: self.game_override,
            packet,
            creation: Some(crate::creation::Credentials {
                account: credentials.account,
                password: credentials.password,
                ..Default::default()
            }),
            realm: self.realm,
            after_creation: true,
        }
    }
}

pub struct Session {
    repeat: Arc<Mutex<Option<crate::combat::Repeat>>>,
    telemetry: Arc<Mutex<crate::telemetry::Telemetry>>,
    state: Arc<Mutex<crate::state::State>>,
    creation: Arc<Mutex<crate::creation::Credentials>>,
    pub events: Receiver<Event>,
    cancelled: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    packets: Arc<AtomicU64>,
    entities: Arc<Mutex<crate::entities::Entities>>,
    movement: Arc<Mutex<crate::movement::Movement>>,
    intent: Arc<Mutex<Option<crate::movement::Plan>>>,
    dialog: Arc<Mutex<crate::dialog::Conversation>>,
    commands: Arc<Mutex<std::collections::VecDeque<Vec<u8>>>>,
    paused: Arc<AtomicBool>,
    portals: Arc<Mutex<crate::portals::Portals>>,
}
impl Session {
    pub fn start(reference: PathBuf, login: Login) -> Result<Self> {
        let telemetry = Arc::new(Mutex::new(crate::telemetry::Telemetry::default()));
        let creation = Arc::new(Mutex::new(crate::creation::Credentials::default()));
        let state = Arc::new(Mutex::new(crate::state::State::default()));
        let (sender, events) = mpsc::sync_channel(16);
        let cancelled = Arc::new(AtomicBool::new(false));
        let socket = Arc::new(Mutex::new(None));
        let packets = Arc::new(AtomicU64::new(0));
        let entities = Arc::new(Mutex::new(crate::entities::Entities::default()));
        let movement = Arc::new(Mutex::new(crate::movement::Movement::default()));
        let intent = Arc::new(Mutex::new(None));
        let dialog = Arc::new(Mutex::new(crate::dialog::Conversation::default()));
        let commands = Arc::new(Mutex::new(std::collections::VecDeque::new()));
        let paused = Arc::new(AtomicBool::new(false));
        let portals = Arc::new(Mutex::new(crate::portals::Portals::default()));
        let repeat = Arc::new(Mutex::new(None));
        let worker = Worker {
            repeat: repeat.clone(),
            telemetry: telemetry.clone(),
            state: state.clone(),
            creation: creation.clone(),
            sender,
            cancelled: cancelled.clone(),
            socket: socket.clone(),
            packets: packets.clone(),
            entities: entities.clone(),
            movement: movement.clone(),
            intent: intent.clone(),
            dialog: dialog.clone(),
            commands: commands.clone(),
            paused: paused.clone(),
            portals: portals.clone(),
            output: RefCell::new(None),
            portal_deadline: RefCell::new(None),
        };
        thread::Builder::new()
            .name("game-session".into())
            .spawn(move || {
                if let Err(error) = worker.run(reference, login)
                    && !worker.cancelled.load(Ordering::Relaxed)
                {
                    let _ = worker.sender.try_send(Event::Failed(error.to_string()));
                }
                worker.cancelled.store(true, Ordering::Relaxed);
                if let Ok(mut socket) = worker.socket.lock()
                    && let Some(socket) = socket.take()
                {
                    let _ = socket.shutdown(Shutdown::Both);
                }
                worker.output.borrow_mut().take();
                if let Ok(mut creation) = worker.creation.lock() {
                    creation.clear();
                }
            })?;
        Ok(Self {
            repeat,
            telemetry,
            state,
            creation,
            events,
            cancelled,
            socket,
            packets,
            entities,
            movement,
            intent,
            dialog,
            commands,
            paused,
            portals,
        })
    }
    pub fn create_character(&self, name: &str, body: u16, profession: u16) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let mut commands = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if commands.len() >= 16 {
            return Err("Command queue is full".into());
        }
        let bytes = self
            .creation
            .lock()
            .map_err(|_| "Creation state lock failed")?
            .request(name, body, profession)?;
        commands.push_back(bytes);
        Ok(())
    }
    pub fn status(&self, revision: Option<u64>) -> Option<crate::state::Snapshot> {
        self.state.lock().ok()?.snapshot_since(revision)
    }
    pub fn telemetry(&self) -> crate::telemetry::Snapshot {
        self.telemetry
            .lock()
            .map(|t| t.snapshot())
            .unwrap_or_default()
    }
    fn transaction(&self, bytes: Vec<u8>) -> Result<()> {
        self.cancel_attack();
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("Wait for an active world connection".into());
        }
        self.queue(bytes)
    }
    pub fn allocate(&self, revision: u64, points: [u8; 4]) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed)
            || self.paused.load(Ordering::Relaxed)
            || self.movement().is_none()
        {
            return Err("An active world connection is required".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Character changed; try again".into());
        }
        let fixed_cap = if snapshot.character.profession == 135 {
            110
        } else {
            120
        };
        if snapshot.character.level <= fixed_cap
            && snapshot.attributes.get(&23).copied().unwrap_or(0) == 0
        {
            return Err(
                format!("First-life attributes are fixed through level {fixed_cap}").into(),
            );
        }
        self.queue(crate::items::allocate(
            points,
            snapshot.attributes.get(&11).copied().unwrap_or(0),
        )?)
    }
    pub fn shop_request(&self, revision: u64, npc: u32, item: u32, sell: bool) -> Result<()> {
        self.shop_quantity(revision, npc, item, sell, 1)
    }
    pub fn purchase(&self, revision: u64, npc: u32, item: u32, quantity: u32) -> Result<()> {
        self.shop_quantity(revision, npc, item, false, quantity)
    }
    fn shop_quantity(
        &self,
        revision: u64,
        npc: u32,
        item: u32,
        sell: bool,
        quantity: u32,
    ) -> Result<()> {
        if !(1..=40).contains(&quantity) {
            return Err("Invalid purchase quantity".into());
        }
        if npc == crate::items::MALL_ID && sell {
            return Err("The Shopping Mall does not buy items".into());
        }
        if npc != crate::items::MALL_ID {
            let movement = self.movement().ok_or("World is not ready")?;
            let entities = self.npcs(None).ok_or("NPC is unavailable")?;
            let target = entities
                .npcs
                .iter()
                .find(|n| n.identity == npc && n.kind == 1)
                .ok_or("Shop is no longer nearby")?;
            if movement.location.x.abs_diff(target.x) > 18
                || movement.location.y.abs_diff(target.y) > 18
            {
                return Err("Move closer to the shop".into());
            }
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Character changed; review the purchase or sale again".into());
        }
        if sell
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Sale item is no longer in inventory".into());
        }
        if !sell && snapshot.items.iter().filter(|i| i.slot == 0).count() + quantity as usize > 40 {
            return Err("Inventory is full".into());
        }
        if !sell {
            return self.transaction(crate::items::buy(npc, item, quantity)?);
        }
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: item,
                kind: if sell { 2 } else { 1 },
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn repair_request(&self, revision: u64, npc: u32, identity: u32) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC is unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 1)
            .ok_or("Shop is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the shop".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        let bytes = crate::items::repair(item)?;
        self.transaction(bytes)
    }
    pub fn warehouse_money(&self, npc: u32, amount: u32, withdraw: bool) -> Result<()> {
        if amount == 0 {
            return Err("Enter a positive silver amount".into());
        }
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 3)
            .ok_or("Warehouse is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the warehouse".into());
        }
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character not ready")?;
        let warehouse = snapshot
            .warehouse
            .as_ref()
            .filter(|w| w.npc == npc && w.ready)
            .ok_or("Wait for warehouse contents")?;
        let available = if withdraw {
            u64::from(warehouse.balance.ok_or("Wait for warehouse savings")?)
        } else {
            snapshot.attributes.get(&4).copied().unwrap_or(0)
        };
        if u64::from(amount) > available {
            return Err("Not enough silver for this amount".into());
        }
        if !withdraw
            && warehouse
                .balance
                .is_none_or(|balance| balance.checked_add(amount).is_none())
            || withdraw
                && snapshot
                    .attributes
                    .get(&4)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(u64::from(amount))
                    > u32::MAX as u64
        {
            return Err("Silver balance would exceed its native limit".into());
        }
        self.transaction(
            crate::items::Action {
                identity: npc,
                parameter: amount,
                kind: if withdraw { 11 } else { 10 },
                timestamp: 0,
            }
            .encode(),
        )?;
        self.queue(
            crate::items::Action {
                identity: npc,
                parameter: 0,
                kind: 9,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn warehouse_request(
        &self,
        npc: u32,
        action: u8,
        item: u32,
        revision: Option<u64>,
    ) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc && n.kind == 3)
            .ok_or("Warehouse is no longer nearby")?;
        if movement.location.x.abs_diff(target.x) > 18
            || movement.location.y.abs_diff(target.y) > 18
        {
            return Err("Move closer to the warehouse".into());
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character not ready")?;
        if revision.is_some_and(|r| r != snapshot.revision) {
            return Err("Inventory changed; select the item again".into());
        }
        if action == 1
            && !snapshot
                .items
                .iter()
                .any(|i| i.identity == item && i.slot == 0)
        {
            return Err("Select an inventory item to store".into());
        }
        if action == 2 {
            if snapshot.items.iter().filter(|i| i.slot == 0).count() >= 40 {
                return Err("Inventory is full".into());
            }
            if !snapshot.warehouse.as_ref().is_some_and(|w| {
                w.npc == npc && w.ready && w.items.iter().any(|i| i.identity == item)
            }) {
                return Err("Stored item is no longer available".into());
            }
        }
        self.transaction(crate::warehouse::request(npc, action, item)?)?;
        if action == 0 {
            state.storage_begin(npc);
            self.queue(
                crate::items::Action {
                    identity: npc,
                    parameter: 0,
                    kind: 9,
                    timestamp: 0,
                }
                .encode(),
            )?;
        }
        Ok(())
    }
    pub fn pickup(&self, id: u32) -> Result<()> {
        let m = self.movement().ok_or("World is not ready")?;
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let s = state.snapshot().ok_or("Character is not ready")?;
        if s.items.iter().filter(|i| i.slot == 0).count() >= 40 {
            return Err("Inventory is full".into());
        }
        let item = s
            .ground
            .iter()
            .find(|i| i.identity == id)
            .ok_or("Item is no longer on the ground")?;
        if m.step.is_some() || [m.location.x, m.location.y] != [item.x, item.y] {
            return Err("Walk onto the item to pick it up".into());
        }
        self.stop();
        self.transaction(item.pickup())
    }
    pub fn item_request(
        &self,
        revision: u64,
        identity: u32,
        kind: u16,
        parameter: u32,
    ) -> Result<()> {
        let state = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?;
        let snapshot = state.snapshot().ok_or("Character is not ready")?;
        if snapshot.revision != revision {
            return Err("Inventory changed; select the item again".into());
        }
        let item = snapshot
            .items
            .iter()
            .find(|i| i.identity == identity)
            .ok_or("Item is no longer owned")?;
        match kind {
            4 if item.slot == 0 && parameter <= 9 => {}
            6 if item.slot != 0 && parameter == u32::from(item.slot) => {
                crate::items::check_unequip(item, &snapshot.items)?;
            }
            3 if item.slot == 0 => {
                let movement = self.movement().ok_or("World not ready")?;
                let x = (parameter >> 16) as u16;
                let y = parameter as u16;
                if x.abs_diff(movement.location.x) > 1 || y.abs_diff(movement.location.y) > 1 {
                    return Err("Drop location changed".into());
                }
            }
            _ => return Err("Invalid item operation for the current slot".into()),
        }
        self.transaction(
            crate::items::Action {
                identity,
                parameter,
                kind,
                timestamp: 0,
            }
            .encode(),
        )
    }
    pub fn received_packets(&self) -> u64 {
        self.packets.load(Ordering::Relaxed)
    }
    pub fn attack(&self, target: u32) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        if self
            .entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .actor(target)
            .is_none()
        {
            return Err("Target is no longer visible".into());
        }
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot attack while dead".into());
        }
        let request = if status
            .items
            .iter()
            .any(|i| i.slot == 4 && i.kind / 1000 == 500)
        {
            crate::combat::shoot
        } else {
            crate::combat::attack
        };
        self.transaction(request(
            movement.identity,
            target,
            [movement.location.x, movement.location.y],
        )?)
    }
    pub fn cancel_attack(&self) {
        cancel_attacks(&self.repeat, &self.commands);
    }
    pub fn set_attack_clip(&self, duration: Duration) -> Result<()> {
        if duration < Duration::from_millis(100) || duration > Duration::from_secs(5) {
            return Err("Unsupported attack clip duration".into());
        }
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_attack_duration(duration);
        Ok(())
    }
    pub fn attack_busy(&self) -> bool {
        self.entities
            .lock()
            .is_ok_and(|e| e.attack_active(Instant::now()))
    }
    pub fn repeat_attack(&self, target: u32, interval: Duration) -> Result<()> {
        if interval < Duration::from_millis(100) || interval > Duration::from_secs(5) {
            return Err("Unsupported attack animation interval".into());
        }
        self.attack(target)?;
        let movement = self.movement().ok_or("World is not ready")?;
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        *self.repeat.lock().map_err(|_| "Attack lock failed")? = Some(crate::combat::Repeat {
            target,
            epoch: movement.epoch,
            map: movement.location.map,
            interval,
            next: Instant::now() + crate::combat::attack_duration(interval, flags),
        });
        Ok(())
    }
    pub fn cast(&self, skill: u16, target: u32, position: [u16; 2]) -> Result<()> {
        let movement = self.movement().ok_or("World is not ready")?;
        let status = self.status(None).ok_or("Character is not ready")?;
        let learned = status
            .skills
            .iter()
            .find(|s| s.identity == skill)
            .ok_or("Skill is not learned")?;
        crate::combat::validate_equipment(skill, &status.items)?;
        if status.attributes.get(&0).copied() == Some(0) {
            return Err("Cannot cast while dead".into());
        }
        // Conquer.exe 0x4c4c9e explicitly centers Hercules on the caster.
        let position = if skill == 1115 && target != 0 {
            [movement.location.x, movement.location.y]
        } else {
            position
        };
        self.transaction(crate::combat::cast(
            movement.identity,
            target,
            position,
            skill,
            learned.level,
        )?)
    }
    pub fn npcs(&self, revision: Option<u64>) -> Option<crate::entities::Snapshot> {
        self.entities.lock().ok()?.snapshot(revision)
    }
    pub fn movement(&self) -> Option<crate::movement::Snapshot> {
        self.movement.lock().ok()?.snapshot
    }
    pub fn plan(&self, plan: crate::movement::Plan) -> Result<bool> {
        self.cancel_attack();
        plan.validate()?;
        if self.paused.load(Ordering::Relaxed)
            && !matches!(plan, crate::movement::Plan::Stop { .. })
        {
            return Ok(false);
        }
        if self.cancelled.load(Ordering::Relaxed) {
            return Err("Connection is closed".into());
        }
        let state = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?;
        if !state
            .snapshot
            .is_some_and(|snapshot| plan.matches(snapshot))
        {
            return Ok(false);
        }
        *self
            .intent
            .lock()
            .map_err(|_| "Movement intent lock failed")? = Some(plan);
        Ok(true)
    }
    pub fn dialog(&self) -> crate::dialog::Snapshot {
        self.dialog
            .lock()
            .map(|d| d.view.clone())
            .unwrap_or_default()
    }
    fn queue(&self, bytes: Vec<u8>) -> Result<()> {
        let mut queue = self
            .commands
            .lock()
            .map_err(|_| "Command queue lock failed")?;
        if queue.len() >= 16 {
            return Err("Too many pending interactions".into());
        }
        queue.push_back(bytes);
        Ok(())
    }
    pub fn contact(&self, npc: u32) -> Result<()> {
        let state = self.movement().ok_or("World is not ready")?;
        let entities = self.npcs(None).ok_or("NPC state unavailable")?;
        let target = entities
            .npcs
            .iter()
            .find(|n| n.identity == npc)
            .ok_or("NPC is no longer nearby")?;
        if state.location.x.abs_diff(target.x) > 18 || state.location.y.abs_diff(target.y) > 18 {
            return Err("Move closer to the NPC".into());
        }
        self.stop();
        if self.paused.load(Ordering::Relaxed) {
            return Err("Wait for the map transition".into());
        }
        let mut dialog = self.dialog.lock().map_err(|_| "Dialog state lock failed")?;
        self.queue(crate::dialog::contact(npc)?)?;
        dialog.begin(npc, state.epoch);
        Ok(())
    }
    pub fn answer(&self, revision: u64, link: u8, text: &str) -> Result<()> {
        let mut dialog = self.dialog.lock().map_err(|_| "Dialog state lock failed")?;
        let mut next = dialog.clone();
        let bytes = if link == 255 {
            next.cancel(revision)?
        } else {
            Some(next.reply(revision, link, text)?)
        };
        if let Some(bytes) = bytes {
            self.queue(bytes)?;
            *dialog = next;
        }
        Ok(())
    }
    pub fn portal(&self, entrance: [u16; 2]) -> Result<()> {
        let state = self.movement().ok_or("World is not ready")?;
        if state.location.x.abs_diff(entrance[0]) > 1 || state.location.y.abs_diff(entrance[1]) > 1
        {
            return Err("Portal entrance is too far away".into());
        }
        self.stop();
        self.queue(
            packet::Action {
                timestamp: 0,
                identity: state.identity,
                data: u32::from(entrance[0]) | (u32::from(entrance[1]) << 16),
                x: state.location.x,
                y: state.location.y,
                facing: state.location.facing,
                subtype: 85,
            }
            .encode(),
        )
    }
    pub fn configure_portals(&self, map: u32, points: Vec<[u16; 2]>) -> Result<bool> {
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?;
        let state = movement.snapshot.ok_or("World is not ready")?;
        if state.location.map != map {
            return Ok(false);
        }
        self.portals
            .lock()
            .map_err(|_| "Portal state lock failed")?
            .configure(state, points)?;
        self.paused.store(false, Ordering::Relaxed);
        Ok(true)
    }
    pub fn world_ready(&self) {
        self.paused.store(false, Ordering::Relaxed);
    }
    pub fn stop(&self) {
        if let Some(snapshot) = self.movement() {
            let _ = self.plan(crate::movement::Plan::Stop {
                epoch: snapshot.epoch,
            });
        }
    }
    pub fn social(&self, action: crate::social::Social) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) || self.paused.load(Ordering::Relaxed) {
            return Err("An active world connection is required".into());
        }
        let status = self.status(None).ok_or("Character is not ready")?;
        if status.attributes.get(&0).copied().unwrap_or(0) == 0 {
            return Err("Cannot perform this action while dead".into());
        }
        let m = self.movement().ok_or("World is not ready")?;
        if !self.plan(crate::movement::Plan::Social {
            epoch: m.epoch,
            action,
        })? {
            return Err("Movement changed; try the action again".into());
        }
        Ok(())
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if let Ok(mut creation) = self.creation.lock() {
            creation.clear();
        }
        self.cancelled.store(true, Ordering::Relaxed);
        if let Ok(mut socket) = self.socket.lock()
            && let Some(socket) = socket.take()
        {
            let _ = socket.shutdown(Shutdown::Both);
        }
    }
}

struct Worker {
    repeat: Arc<Mutex<Option<crate::combat::Repeat>>>,
    telemetry: Arc<Mutex<crate::telemetry::Telemetry>>,
    state: Arc<Mutex<crate::state::State>>,
    creation: Arc<Mutex<crate::creation::Credentials>>,
    sender: SyncSender<Event>,
    cancelled: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    packets: Arc<AtomicU64>,
    entities: Arc<Mutex<crate::entities::Entities>>,
    movement: Arc<Mutex<crate::movement::Movement>>,
    intent: Arc<Mutex<Option<crate::movement::Plan>>>,
    dialog: Arc<Mutex<crate::dialog::Conversation>>,
    commands: Arc<Mutex<std::collections::VecDeque<Vec<u8>>>>,
    paused: Arc<AtomicBool>,
    portals: Arc<Mutex<crate::portals::Portals>>,
    output: RefCell<Option<Output>>,
    portal_deadline: RefCell<Option<Instant>>,
}
struct Output {
    stream: TcpStream,
    cipher: Cfb,
    started: Instant,
}
fn cancel_attacks(
    repeat: &Mutex<Option<crate::combat::Repeat>>,
    commands: &Mutex<std::collections::VecDeque<Vec<u8>>>,
) {
    if let Ok(mut repeat) = repeat.lock() {
        *repeat = None;
    }
    if let Ok(mut commands) = commands.lock() {
        commands.retain(|bytes| {
            !(packet::word(bytes, 2).ok() == Some(1022)
                && matches!(packet::word(bytes, 20).ok(), Some(2 | 25)))
        });
    }
}
impl Worker {
    fn pump_attack(&self) -> Result<()> {
        let requested = self
            .repeat
            .lock()
            .map_err(|_| "Attack lock failed")?
            .clone();
        let Some(attack) = requested.as_ref() else {
            return Ok(());
        };
        let movement = self
            .movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .snapshot;
        let status = self
            .state
            .lock()
            .map_err(|_| "Character lock failed")?
            .snapshot();
        let entities = self.entities.lock().map_err(|_| "Entity lock failed")?;
        let target = entities.actor(attack.target);
        let valid = movement
            .zip(status.as_ref())
            .zip(target)
            .filter(|((m, s), target)| {
                !self.paused.load(Ordering::Relaxed)
                    && m.epoch == attack.epoch
                    && m.location.map == attack.map
                    && s.attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(s.character.health))
                        > 0
                    && target.motion != crate::actors::Motion::Dead
                    && target
                        .attributes
                        .get(&0)
                        .copied()
                        .unwrap_or(u64::from(target.spawn.health))
                        > 0
            });
        let mut repeat = self.repeat.lock().map_err(|_| "Attack lock failed")?;
        if *repeat != requested {
            return Ok(());
        }
        let Some(((movement, status), target)) = valid else {
            *repeat = None;
            return Ok(());
        };
        if movement.step.is_some()
            || movement
                .location
                .x
                .abs_diff(target.position[0])
                .max(movement.location.y.abs_diff(target.position[1]))
                > 1
        {
            return Ok(());
        }
        drop(entities);
        if !repeat
            .as_mut()
            .expect("unchanged repeat intent")
            .due(Instant::now())
        {
            return Ok(());
        }
        let flags = status.attributes.get(&26).copied().unwrap_or(0);
        let repeat_state = repeat.as_mut().expect("unchanged repeat intent");
        repeat_state.next =
            Instant::now() + crate::combat::attack_duration(repeat_state.interval, flags);
        let request = if status
            .items
            .iter()
            .any(|i| i.slot == 4 && i.kind / 1000 == 500)
        {
            crate::combat::shoot
        } else {
            crate::combat::attack
        };
        let mut bytes = request(movement.identity, attack.target, movement.destination())?;
        crate::combat::stamp_request(&mut bytes, self.timestamp())?;
        drop(repeat);
        self.send(bytes)
    }
    fn send(&self, mut bytes: Vec<u8>) -> Result<()> {
        let local_identity = if packet::word(&bytes, 2)? == 1101 {
            self.movement
                .lock()
                .map_err(|_| "Movement lock failed")?
                .snapshot
                .map(|m| m.identity)
        } else {
            None
        };
        let presentation = crate::combat::Event::sent(&bytes, local_identity)?;
        let mut output = self.output.borrow_mut();
        let output = output.as_mut().ok_or("Game writer is not ready")?;
        bytes.extend_from_slice(b"TQClient");
        output.cipher.encrypt(&mut bytes);
        output.stream.write_all(&bytes)?;
        if let Some(event) = presentation {
            self.entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .combat(event);
        }
        Ok(())
    }
    fn timestamp(&self) -> u32 {
        self.output
            .borrow()
            .as_ref()
            .map_or(0, |output| output.started.elapsed().as_millis() as u32)
    }
    fn pump_movement(&self) -> Result<()> {
        if self.output.borrow().is_none() {
            return Ok(());
        }
        let flags = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .status_flags();
        self.movement
            .lock()
            .map_err(|_| "Movement lock failed")?
            .set_status_flags(flags);
        self.entities
            .lock()
            .map_err(|_| "Entity state lock failed")?
            .set_local_flags(flags);
        let xp_clear = self
            .state
            .lock()
            .map_err(|_| "Character state lock failed")?
            .expire_xp(Instant::now());
        if let Some(mut action) = xp_clear {
            action.timestamp = self.timestamp();
            self.send(action.encode())?;
        }
        for _ in 0..16 {
            let bytes = self
                .commands
                .lock()
                .map_err(|_| "Command queue lock failed")?
                .pop_front();
            let Some(mut bytes) = bytes else {
                break;
            };
            if packet::word(&bytes, 2)? == 1022 {
                crate::combat::stamp_request(&mut bytes, self.timestamp())?;
            }
            if packet::word(&bytes, 2)? == 1010 && packet::word(&bytes, 22)? == 85 {
                bytes[4..8].copy_from_slice(&self.timestamp().to_le_bytes());
                self.paused.store(true, Ordering::Relaxed);
                self.portal_deadline
                    .replace(Some(Instant::now() + Duration::from_secs(8)));
            }
            self.send(bytes)?;
        }
        if self
            .portal_deadline
            .borrow()
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.portal_deadline.take();
            self.paused.store(false, Ordering::Relaxed);
        }
        let packet = {
            let mut state = self
                .movement
                .lock()
                .map_err(|_| "Movement state lock failed")?;
            let mut intent = self
                .intent
                .lock()
                .map_err(|_| "Movement intent lock failed")?;
            let defer = matches!(
                intent.as_ref(),
                Some(crate::movement::Plan::Route { .. } | crate::movement::Plan::Jump { .. })
            ) && self
                .entities
                .lock()
                .map_err(|_| "Entity state lock failed")?
                .attack_active(Instant::now());
            let plan = if defer { None } else { intent.take() };
            drop(intent);
            if let Some(plan) = plan {
                state.plan(plan)?;
            }
            if self.paused.load(Ordering::Relaxed) {
                None
            } else {
                let entrance = state
                    .snapshot
                    .and_then(|snapshot| self.portals.lock().ok()?.poll(snapshot, Instant::now()));
                if let Some(entrance) = entrance {
                    let snapshot = state.snapshot.ok_or("Missing portal position")?;
                    state.plan(crate::movement::Plan::Stop {
                        epoch: snapshot.epoch,
                    })?;
                    self.paused.store(true, Ordering::Relaxed);
                    self.portal_deadline
                        .replace(Some(Instant::now() + Duration::from_secs(8)));
                    Some(
                        packet::Action {
                            timestamp: self.timestamp(),
                            identity: snapshot.identity,
                            data: u32::from(entrance[0]) | (u32::from(entrance[1]) << 16),
                            x: snapshot.location.x,
                            y: snapshot.location.y,
                            facing: snapshot.location.facing,
                            subtype: 85,
                        }
                        .encode(),
                    )
                } else {
                    state.advance(Instant::now(), self.timestamp())?
                }
            }
        };
        if let Some(packet) = packet {
            self.send(packet)?;
        }
        self.pump_attack()?;
        let active = self
            .movement
            .lock()
            .map_err(|_| "Movement state lock failed")?
            .snapshot
            .is_some();
        if active {
            let ping = self
                .telemetry
                .lock()
                .map_err(|_| "Telemetry lock failed")?
                .poll_ping(Instant::now(), self.timestamp());
            if let Some(ping) = ping {
                self.send(ping)?;
            }
        }
        Ok(())
    }
    fn phase(&self, phase: Phase) -> Result<()> {
        self.sender
            .try_send(Event::Phase(phase))
            .map_err(|_| "Session event queue unavailable".into())
    }
    fn active(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            Err("Connection cancelled".into())
        } else {
            Ok(())
        }
    }
    fn connect(&self, address: SocketAddr) -> Result<TcpStream> {
        self.active()?;
        let stream = TcpStream::connect_timeout(&address, Duration::from_secs(5))?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_millis(100)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.set_nodelay(true)?;
        let mut owned = self
            .socket
            .lock()
            .map_err(|_| "Session socket lock failed")?;
        *owned = Some(stream.try_clone()?);
        drop(owned);
        self.active()?;
        Ok(stream)
    }
    fn read(&self, stream: &mut TcpStream, bytes: &mut [u8], deadline: Instant) -> Result<()> {
        let mut offset = 0;
        while offset < bytes.len() {
            self.active()?;
            self.pump_movement()?;
            if Instant::now() >= deadline {
                return Err("Server response timed out".into());
            }
            match stream.read(&mut bytes[offset..]) {
                Ok(0) => return Err("Server closed the connection".into()),
                Ok(count) => offset += count,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock
                            | std::io::ErrorKind::TimedOut
                            | std::io::ErrorKind::Interrupted
                    ) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
    fn account_packet(
        &self,
        stream: &mut TcpStream,
        cipher: &mut AccountCipher,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let mut head = [0; 4];
        self.read(stream, &mut head, deadline)?;
        cipher.inverse(&mut head);
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid account packet size".into());
        }
        let mut result = vec![0; size];
        result[..4].copy_from_slice(&head);
        self.read(stream, &mut result[4..], deadline)?;
        cipher.inverse(&mut result[4..]);
        Ok(result)
    }
    fn game_packet(
        &self,
        stream: &mut TcpStream,
        cipher: &mut Cfb,
        deadline: Instant,
    ) -> Result<Vec<u8>> {
        let mut head = [0; 4];
        self.read(stream, &mut head, deadline)?;
        cipher.decrypt(&mut head);
        let size = usize::from(packet::word(&head, 0)?);
        if !(4..=1024).contains(&size) {
            return Err("Invalid game packet size".into());
        }
        let mut result = vec![0; size + 8];
        result[..4].copy_from_slice(&head);
        self.read(stream, &mut result[4..], deadline)?;
        cipher.decrypt(&mut result[4..]);
        packet::frame(&result, b"TQServer")?.ok_or("Incomplete game frame")?;
        result.truncate(size);
        self.packets.fetch_add(1, Ordering::Relaxed);
        Ok(result)
    }
    fn run(&self, reference: PathBuf, mut login: Login) -> Result<()> {
        // Read-only native mathematical constants, never execute the reference.
        if std::fs::metadata(&reference)?.len() > 64 * 1024 * 1024 {
            return Err("Cipher reference is too large".into());
        }
        let seed = crypto::native_seed(&std::fs::read(&reference)?)?;
        self.telemetry
            .lock()
            .map_err(|_| "Telemetry lock failed")?
            .reset();
        self.phase(Phase::ConnectingAccount)?;
        let mut account = self.connect(login.target)?;
        self.phase(Phase::Authenticating)?;
        let mut auth_tx = AccountCipher::new(false);
        auth_tx.inverse(&mut login.packet);
        account.write_all(&login.packet)?;
        login.packet.fill(0);
        let mut auth_rx = AccountCipher::new(false);
        let account_deadline = Instant::now() + Duration::from_secs(15);
        let mut redirect = None;
        // The local compatibility bridge may supply the native calendar before
        // its redirect. Keep one continuous receive cipher and bound the prelude.
        for _ in 0..4 {
            let packet = self.account_packet(&mut account, &mut auth_rx, account_deadline)?;
            if packet::word(&packet, 2)? == 1033 {
                self.telemetry
                    .lock()
                    .map_err(|_| "Telemetry lock failed")?
                    .time(&packet, Instant::now())?;
            } else {
                redirect = Some(packet);
                break;
            }
        }
        let redirect = redirect.ok_or("Excessive account calendar prelude")?;
        packet::sized(&redirect, 1055, 28)?;
        let identity = packet::dword(&redirect, 4)?;
        let token = packet::dword(&redirect, 8)?;
        if identity == 0 {
            return Err(format!("Login rejected by the account server (code {token})").into());
        }
        let mut creation = login
            .creation
            .take()
            .ok_or("Missing creation credentials")?;
        creation.identity = identity;
        *self
            .creation
            .lock()
            .map_err(|_| "Creation state lock failed")? = creation;
        let ip = std::str::from_utf8(packet::fixed(&redirect, 12)?)?.parse::<IpAddr>()?;
        let game_address = login.game_override.unwrap_or(SocketAddr::new(ip, 5816));
        let mut ack = [0; 28];
        ack[..2].copy_from_slice(&28_u16.to_le_bytes());
        ack[2..4].copy_from_slice(&1052_u16.to_le_bytes());
        ack[4..8].copy_from_slice(&identity.to_le_bytes());
        ack[12..19].copy_from_slice(b"res.dat");
        auth_tx.inverse(&mut ack);
        // Some account replacements close immediately after their redirect.
        // Preserve the native acknowledgement attempt without discarding an
        // already accepted redirect just because that account socket is gone.
        let _ = account.write_all(&ack);
        let _ = account.shutdown(Shutdown::Both);
        self.phase(Phase::ConnectingGame)?;
        let mut game = self.connect(game_address)?;
        self.phase(Phase::KeyExchange)?;
        let mut bootstrap = crypto::bootstrap(&seed)?;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut first = [0; 15];
        self.read(&mut game, &mut first, deadline)?;
        bootstrap.decrypt(&mut first);
        let declared = packet::dword(&first, 11)? as usize;
        if !(12..=1024).contains(&declared) || declared + 11 < 15 {
            return Err("Invalid game exchange size".into());
        }
        let mut hello = vec![0; declared + 11];
        hello[..15].copy_from_slice(&first);
        self.read(&mut game, &mut hello[15..], deadline)?;
        bootstrap.decrypt(&mut hello[15..]);
        let greeting = packet::greeting(&hello)?;
        let (public, mut key) = exchange(&greeting)?;
        let mut prefix = [0; 7];
        random(&mut prefix)?;
        let mut junk = [0; 12];
        random(&mut junk)?;
        let mut reply = packet::reply(prefix, &junk, public.as_bytes())?;
        crypto::bootstrap(&seed)?.encrypt(&mut reply);
        // Flush the bootstrap reply before using either negotiated direction.
        game.write_all(&reply)?;
        let mut rx = Cfb {
            cipher: seed.clone().keyed(&key)?,
            iv: greeting.server_iv,
            index: 0,
        };
        let mut tx = Cfb {
            cipher: seed.keyed(&key)?,
            iv: greeting.client_iv,
            index: 0,
        };
        key.fill(0);
        let mut admission = vec![0; 28];
        admission[..2].copy_from_slice(&28_u16.to_le_bytes());
        admission[2..4].copy_from_slice(&1052_u16.to_le_bytes());
        admission[4..8].copy_from_slice(&identity.to_le_bytes());
        admission[8..12].copy_from_slice(&token.to_le_bytes());
        admission[12..14].copy_from_slice(&123_u16.to_le_bytes());
        admission[14..16].copy_from_slice(b"EN");
        admission.extend_from_slice(b"TQClient");
        tx.encrypt(&mut admission);
        game.write_all(&admission)?;
        self.phase(Phase::WaitingForCharacter)?;
        let started = Instant::now();
        self.output.replace(Some(Output {
            stream: game.try_clone()?,
            cipher: tx,
            started,
        }));
        game.set_read_timeout(Some(Duration::from_millis(10)))?;
        let mut entry = None;
        let mut character_info = None;
        let mut items = std::collections::BTreeMap::new();
        let mut creation_started: Option<Instant> = None;
        let initialization_deadline = started + Duration::from_secs(30);
        let mut creation_request_started: Option<Instant> = None;
        loop {
            // Irrelevant packets must not extend the initialization deadline.
            let pending_creation = self
                .creation
                .lock()
                .map_err(|_| "Creation state lock failed")?
                .pending;
            let deadline = if pending_creation {
                *creation_request_started.get_or_insert_with(Instant::now) + Duration::from_secs(15)
            } else if let Some(started) = creation_started {
                started + Duration::from_secs(900)
            } else if entry.as_ref().is_some_and(|e: &Entry| e.expected == 130) {
                Instant::now() + Duration::from_secs(60)
            } else {
                initialization_deadline
            };
            let packet = self.game_packet(&mut game, &mut rx, deadline)?;
            if packet::word(&packet, 2)? == 1004 && entry.is_none() {
                let talk = crate::creation::Talk::decode(&packet)?;
                if talk.system() && [2100, 2101].contains(&talk.channel) {
                    let mut creation = self
                        .creation
                        .lock()
                        .map_err(|_| "Creation state lock failed")?;
                    if talk.channel == 2101
                        && talk.message == "NEW_ROLE"
                        && !creation.ready
                        && !creation.pending
                    {
                        if login.after_creation {
                            return Err("Server accepted creation but did not return the character on fresh admission".into());
                        }
                        creation.ready = true;
                        creation_started = Some(Instant::now());
                        self.sender
                            .try_send(Event::CreationRequired)
                            .map_err(|_| "Session event queue unavailable")?;
                    } else if talk.channel == 2100 && creation.pending {
                        creation.pending = false;
                        creation_request_started = None;
                        if talk.message == "ANSWER_OK" {
                            let next = login.after_registration(&creation);
                            creation.clear();
                            drop(creation);
                            self.sender
                                .try_send(Event::CreationAccepted)
                                .map_err(|_| "Session event queue unavailable")?;
                            self.output.borrow_mut().take();
                            let _ = game.shutdown(Shutdown::Both);
                            drop(game);
                            return self.run(reference, next);
                        } else {
                            self.sender
                                .try_send(Event::CreationRejected(talk.message))
                                .map_err(|_| "Session event queue unavailable")?;
                        }
                    } else if talk.message != "NEW_ROLE" && talk.message != "ANSWER_OK" {
                        return Err(format!("Game admission rejected: {}", talk.message).into());
                    }
                }
            } else if packet::word(&packet, 2)? == 1033 {
                self.telemetry
                    .lock()
                    .map_err(|_| "Telemetry lock failed")?
                    .time(&packet, Instant::now())?;
            } else if packet::word(&packet, 2)? == 1004 {
                let talk = crate::creation::Talk::decode(&packet)?;
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .message(talk.message.replace('~', " "))?;
            } else if packet::word(&packet, 2)? == 1006 {
                self.creation
                    .lock()
                    .map_err(|_| "Creation state lock failed")?
                    .clear();
                creation_started = None;
                if entry.is_some() {
                    return Err("Duplicate initial character data".into());
                }
                let character = packet::user_info(&packet)?;
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .initialize(character.clone())?;
                let identity = character.identity;
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .set_local_identity(identity);
                character_info = Some(character.clone());
                self.phase(Phase::CharacterReceived)?;
                self.sender
                    .try_send(Event::Character(character))
                    .map_err(|_| "Session event queue unavailable")?;
                let state = Entry::new(identity)?;
                self.send(state.request(started).encode())?;
                entry = Some(state);
                self.phase(Phase::WaitingForWorld)?;
            } else if packet::word(&packet, 2)? == 1010 {
                let action = packet::Action::decode(&packet)?;
                if matches!(action.subtype, 109 | 110) {
                    self.state
                        .lock()
                        .map_err(|_| "Character lock failed")?
                        .forget(action);
                }
                if let Some(entry) = &mut entry
                    && entry.expected == 130
                    && (action.subtype == 86 && action.identity == entry.identity
                        || action.subtype == 74)
                {
                    if action.data == 0 || action.facing > 7 {
                        return Err("Invalid server map transfer".into());
                    }
                    let location = packet::WorldLocation {
                        map: action.data,
                        x: action.x,
                        y: action.y,
                        facing: action.facing,
                    };
                    entry.location = Some(location);
                    self.portal_deadline.take();
                    {
                        let mut movement = self
                            .movement
                            .lock()
                            .map_err(|_| "Movement state lock failed")?;
                        self.paused.store(true, Ordering::Relaxed);
                        movement.transfer(location);
                    }
                    self.intent
                        .lock()
                        .map_err(|_| "Movement intent lock failed")?
                        .take();
                    self.commands
                        .lock()
                        .map_err(|_| "Command queue lock failed")?
                        .clear();
                    self.dialog
                        .lock()
                        .map_err(|_| "Dialog state lock failed")?
                        .clear();
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .storage_clear();
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .clear();
                    let snapshot = self
                        .state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .snapshot()
                        .ok_or("Missing character state")?;
                    self.sender
                        .try_send(Event::World(packet::World {
                            character: snapshot.character,
                            location,
                            items: snapshot.items,
                        }))
                        .map_err(|_| "Session event queue unavailable")?;
                    continue;
                }
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .action(action);
                let acknowledgement = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement state lock failed")?
                    .receive(action, self.timestamp())?;
                if action.subtype == 108 && acknowledgement.is_some() {
                    cancel_attacks(&self.repeat, &self.commands);
                }
                if let Some(packet) = acknowledgement {
                    self.send(packet)?;
                }
                if action.subtype == 132 {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .remove(action.identity);
                }
                if let Some(entry) = &mut entry
                    && entry.accept(action)?
                {
                    self.send(entry.request(started).encode())?;
                    if entry.expected == 130 {
                        self.movement
                            .lock()
                            .map_err(|_| "Movement state lock failed")?
                            .activate(entry.identity, entry.location.ok_or("Missing server map")?);
                        self.phase(Phase::WorldReceived)?;
                        self.sender
                            .try_send(Event::World(packet::World {
                                character: character_info
                                    .clone()
                                    .ok_or("Missing character data")?,
                                location: entry.location.ok_or("Missing server map")?,
                                items: self
                                    .state
                                    .lock()
                                    .map_err(|_| "Character state lock failed")?
                                    .snapshot()
                                    .ok_or("Missing character state")?
                                    .items,
                            }))
                            .map_err(|_| "Session event queue unavailable")?;
                    }
                }
            } else if packet::word(&packet, 2)? == 1015 && packet.get(8) == Some(&10) {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::RoleEffect(
                        crate::combat::RoleEffect::decode(&packet)?,
                    ));
            } else if packet::word(&packet, 2)? == 1022 {
                let interaction = crate::combat::Interaction::decode(&packet)?;
                if interaction.kind == 14
                    && self
                        .movement
                        .lock()
                        .map_err(|_| "Movement lock failed")?
                        .snapshot
                        .is_some_and(|s| s.identity == interaction.target)
                {
                    cancel_attacks(&self.repeat, &self.commands);
                }
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .combat(&interaction);
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .combat(crate::combat::Event::Interaction(interaction));
            } else if packet::word(&packet, 2)? == 1105 {
                let mut spell = crate::combat::SpellEffect::decode(&packet)?;
                spell.source_position = self
                    .movement
                    .lock()
                    .map_err(|_| "Movement lock failed")?
                    .snapshot
                    .filter(|m| m.identity == spell.actor)
                    .map(|m| m.destination());
                let mut entities = self
                    .entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?;
                if spell.source_position.is_none() {
                    spell.source_position = entities.actor(spell.actor).map(|a| a.position);
                }
                entities.combat(crate::combat::Event::Spell(spell));
            } else if packet::word(&packet, 2)? == 1025 {
                self.state
                    .lock()
                    .map_err(|_| "Character lock failed")?
                    .proficiency(crate::combat::Proficiency::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1103 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .skill(crate::combat::Skill::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1017 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .attributes(&packet)?;
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| "Character state lock failed")?;
                state.receive(&packet)?;
                if let Some(snapshot) = state.snapshot() {
                    character_info = Some(snapshot.character);
                }
            } else if packet::word(&packet, 2)? == 2064 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .nobility(&packet)?;
            } else if packet::word(&packet, 2)? == 2032 {
                self.dialog
                    .lock()
                    .map_err(|_| "Dialog state lock failed")?
                    .receive(crate::dialog::Message::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1014 {
                let spawn = crate::actors::Spawn::decode(&packet)?;
                if character_info
                    .as_ref()
                    .is_none_or(|c| c.identity != spawn.identity)
                {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .spawn(spawn)?;
                }
            } else if packet::word(&packet, 2)? == 1005 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .walk(&packet)?;
            } else if packet::word(&packet, 2)? == 2030 {
                self.entities
                    .lock()
                    .map_err(|_| "Entity state lock failed")?
                    .upsert(packet::NpcInfo::decode(&packet)?)?;
            } else if packet::word(&packet, 2)? == 1106 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .guild(crate::guild::Guild::decode(&packet)?);
            } else if packet::word(&packet, 2)? == 1101 {
                let item = crate::ground::Item::decode(&packet)?;
                if item.action == 3 {
                    self.entities
                        .lock()
                        .map_err(|_| "Entity state lock failed")?
                        .combat(crate::combat::Event::Pickup {
                            actor: item.identity,
                            position: [item.x, item.y],
                        });
                }
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .ground(item)?;
            } else if packet::word(&packet, 2)? == 1102 {
                self.state
                    .lock()
                    .map_err(|_| "Character state lock failed")?
                    .storage(&packet)?;
            } else if packet::word(&packet, 2)? == 1009 {
                let action = crate::items::Action::decode(&packet)?;
                if action.kind == 27 {
                    self.telemetry
                        .lock()
                        .map_err(|_| "Telemetry lock failed")?
                        .ping(action, Instant::now());
                } else {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .item_action(action)?;
                }
            } else if packet::word(&packet, 2)? == 1008 {
                let item = packet::ItemInfo::decode(&packet)?;
                // Initial add/update records only. Observe-other-player records
                // must not become the local character's equipment.
                if [1, 3].contains(&item.mode) {
                    self.state
                        .lock()
                        .map_err(|_| "Character state lock failed")?
                        .item(item.clone())?;
                    if item.identity == 0 || item.kind == 0 {
                        return Err("Invalid item identity/type".into());
                    }
                    if items.len() >= 512 && !items.contains_key(&item.identity) {
                        return Err("Initial inventory exceeds bounded capacity".into());
                    }
                    items.insert(item.identity, item);
                }
            }
            // Other valid packet kinds are counted, never interpreted as a
            // fabricated successful world/creation transition.
        }
    }
}

// Conquer.exe 004e9e9e and 004c06dd: 74 -> 75 -> 76 -> 77 -> 78 -> 97 -> 130.
// This is initialization only, not movement, portals or entity synchronization.
struct Entry {
    identity: u32,
    expected: u16,
    location: Option<packet::WorldLocation>,
}
impl Entry {
    fn new(identity: u32) -> Result<Self> {
        if identity == 0 {
            return Err("Invalid character identity".into());
        }
        Ok(Self {
            identity,
            expected: 74,
            location: None,
        })
    }
    fn request(&self, started: Instant) -> packet::Action {
        packet::Action {
            timestamp: started.elapsed().as_millis() as u32,
            identity: self.identity,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: self.expected,
        }
    }
    #[cfg(test)]
    fn changes_map(&self, action: packet::Action) -> bool {
        if self.expected != 130
            || !(action.subtype == 74 || action.subtype == 86 && action.identity == self.identity)
        {
            return false;
        }
        self.location
            .is_some_and(|location| location.map != action.data)
    }
    fn accept(&mut self, action: packet::Action) -> Result<bool> {
        // The original type-74 receiver overwrites its actor field with the
        // local character ID; it is not a reliable server identity field.
        if action.subtype != self.expected
            || self.expected == 130
            || (action.subtype != 74 && action.identity != self.identity)
        {
            return Ok(false);
        }
        if action.subtype == 74 {
            if action.data == 0 || action.facing > 7 {
                return Err("Invalid initial server map/facing".into());
            }
            self.location = Some(packet::WorldLocation {
                map: action.data,
                x: action.x,
                y: action.y,
                facing: action.facing,
            });
        }
        self.expected = match self.expected {
            74..=77 => self.expected + 1,
            78 => 97,
            97 => 130,
            _ => unreachable!(),
        };
        Ok(true)
    }
}

fn exchange(greeting: &packet::Greeting) -> Result<(String, Vec<u8>)> {
    let p = BigUint::parse_bytes(greeting.prime.as_bytes(), 16).ok_or("Invalid DH prime")?;
    let peer =
        BigUint::parse_bytes(greeting.public.as_bytes(), 16).ok_or("Invalid DH public key")?;
    if peer <= BigUint::from(1_u8) || peer >= &p - BigUint::from(1_u8) {
        return Err("Invalid server DH public range".into());
    }
    let mut exponent = [0; 32];
    random(&mut exponent)?;
    let private = BigUint::from_bytes_be(&exponent) + BigUint::from(2_u8);
    exponent.fill(0);
    let public = BigUint::from(5_u8).modpow(&private, &p);
    let minimal = peer.modpow(&private, &p).to_bytes_be();
    if minimal.is_empty() || minimal.len() > 64 {
        return Err("Invalid native shared-secret width".into());
    }
    let mut key = vec![0; 64];
    key[..minimal.len()].copy_from_slice(&minimal);
    let mut public = public.to_str_radix(16).to_ascii_uppercase();
    if public.len() % 2 != 0 {
        public.insert(0, '0');
    }
    Ok((public, key))
}
fn random(bytes: &mut [u8]) -> Result<()> {
    #[cfg(windows)]
    {
        #[link(name = "advapi32")]
        unsafe extern "system" {
            #[link_name = "SystemFunction036"]
            fn random_system(buffer: *mut u8, length: u32) -> u8;
        }
        // RtlGenRandom fills exactly the supplied, bounded buffer.
        if unsafe { random_system(bytes.as_mut_ptr(), bytes.len() as u32) } == 0 {
            return Err("System randomness unavailable".into());
        }
    }
    #[cfg(not(windows))]
    {
        std::fs::File::open("/dev/urandom")?.read_exact(bytes)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn cancelling_an_attack_discards_unsent_melee_and_bow_but_keeps_other_commands() {
        let repeat = std::sync::Mutex::new(Some(crate::combat::Repeat {
            target: 400001,
            map: 1002,
            epoch: 7,
            interval: std::time::Duration::from_millis(500),
            next: std::time::Instant::now(),
        }));
        let magic = crate::combat::cast(1000001, 0, [20, 30], 1115, 0).unwrap();
        let commands = std::sync::Mutex::new(std::collections::VecDeque::from([
            crate::combat::attack(1000001, 400001, [20, 30]).unwrap(),
            magic.clone(),
            crate::combat::shoot(1000001, 400001, [20, 30]).unwrap(),
        ]));
        super::cancel_attacks(&repeat, &commands);
        assert!(repeat.lock().unwrap().is_none());
        assert_eq!(
            commands.lock().unwrap().iter().collect::<Vec<_>>(),
            vec![&magic]
        );
    }
    use super::*;
    #[test]
    fn entry_requires_ordered_acknowledgements_and_retains_the_server_location() {
        let mut state = Entry::new(42).unwrap();
        let clock = Instant::now();
        let mut reply = state.request(clock);
        reply.subtype = 75;
        assert!(!state.accept(reply).unwrap());
        reply.subtype = 74;
        reply.identity = 0; // Native receiver substitutes the local identity.
        reply.data = 1015;
        reply.x = 286;
        reply.y = 90;
        reply.facing = 7;
        assert!(state.accept(reply).unwrap());
        assert!(!state.accept(reply).unwrap()); // duplicate map reply
        for subtype in [75, 76, 77, 78, 97] {
            let mut reply = state.request(clock);
            assert_eq!(reply.subtype, subtype);
            reply.identity = 99;
            assert!(!state.accept(reply).unwrap());
            reply.identity = 42;
            let bytes = reply.encode();
            for end in 0..bytes.len() {
                assert!(packet::Action::decode(&bytes[..end]).is_err());
            }
            assert!(
                state
                    .accept(packet::Action::decode(&bytes).unwrap())
                    .unwrap()
            );
        }
        assert_eq!(state.expected, 130);
        let mut teleport = state.request(clock);
        teleport.subtype = 86;
        teleport.data = 1015;
        teleport.x = 286;
        teleport.y = 90;
        assert!(!state.changes_map(teleport));
        teleport.data = 1002;
        assert!(state.changes_map(teleport));
        teleport.identity = 99;
        assert!(!state.changes_map(teleport));
        teleport.subtype = 74;
        assert!(state.changes_map(teleport));
        assert_eq!(
            state.location,
            Some(packet::WorldLocation {
                map: 1015,
                x: 286,
                y: 90,
                facing: 7
            })
        );
        assert!(!state.accept(state.request(clock)).unwrap());
        assert!(Entry::new(0).is_err());
        let mut state = Entry::new(42).unwrap();
        assert!(state.accept(state.request(clock)).is_err()); // map zero
    }
    #[test]
    fn client_accepts_loopback_lan_and_other_ip_endpoints_without_a_self_ip_filter() {
        // Validation only; this test never connects to these addresses.
        for address in [
            "127.0.0.1:9958",
            "192.168.1.5:9958",
            "203.0.113.7:9958",
            "[::1]:9958",
        ] {
            let address: SocketAddr = address.parse().unwrap();
            let request =
                Login::new(address, Some(address), "Fixture", "user", "password").unwrap();
            assert_eq!(request.target, address);
            assert_eq!(request.game_override, Some(address));
        }
    }
}
