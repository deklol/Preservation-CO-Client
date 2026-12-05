// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use crate::action::Action;
use crate::simulation_clock::{STEP, SimulationClock};
use crate::{assets::Result, character::Character, map::Map, movement::Player};
use std::time::Duration;

pub fn weapon_hands(character: &Character) -> Result<()> {
    let cool = character
        .cool
        .as_ref()
        .ok_or("Super preview armor is missing its Cool effect")?;
    let expected = match character.profession {
        Some(10) => "warrior-s",
        Some(20) => "fighter-s",
        Some(40) => "archer-s",
        Some(100) => "taoist-s",
        _ => return Err("Unknown Cool effect profession".into()),
    };
    if cool.name != expected || !cool.duration.is_finite() || cool.duration <= 0. || cool.delay < 0.
    {
        return Err("Wrong native Cool effect profile".into());
    }
    for cool in std::iter::once(cool).chain(character.cool_full.as_ref()) {
        let action = Action::Social(sandbox_net::social::Social::Cool);
        if cool
            .sample(action, Some(cool.delay + cool.duration + 1.))
            .is_some()
            || cool.sample(Action::Idle, Some(cool.delay)).is_some()
        {
            return Err("Cool effect repeats or leaks into another action".into());
        }
        for seconds in [0., cool.duration * 0.5, cool.duration * 0.99] {
            for part in &cool.parts {
                let vertices = character.vertices(part, seconds, action, 0., None);
                if vertices.is_empty()
                    || vertices
                        .iter()
                        .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                {
                    return Err("Cool effect has invalid authored geometry".into());
                }
            }
            for particle in &cool.particles {
                if character
                    .particle_vertices(particle, seconds, action, 0., None)
                    .iter()
                    .any(|(p, uv, a)| p.iter().chain(uv).any(|v| !v.is_finite()) || !a.is_finite())
                {
                    return Err("Cool effect has invalid particles".into());
                }
            }
        }
        println!(
            "Cool effect OK: {} body {}, delay {:.0} ms, one {:.0} ms cycle",
            cool.name,
            character.body_id,
            cool.delay * 1000.,
            cool.duration * 1000.
        );
    }
    use sandbox_data::weapon_action::WeaponSlot::{Main, Off};
    let expected: &[(u32, sandbox_data::weapon_action::WeaponSlot, &str)] =
        match character.profession {
            Some(10) => &[(420_239, Main, "v_r_weapon"), (480_239, Off, "v_l_weapon")],
            Some(20) => &[(410_339, Main, "v_r_weapon"), (900_109, Off, "v_l_weapon")],
            Some(40) => &[(500_329, Main, "v_l_weapon")],
            Some(100) => &[(421_339, Main, "v_r_weapon")],
            _ => return Err("Hand audit requires a class preview".into()),
        };
    if character.weapons.len() != expected.len() {
        return Err("Unexpected preview weapon count".into());
    }
    for (binding, (item, slot, socket)) in character.weapons.iter().zip(expected) {
        if binding.item != *item || binding.slot != *slot || binding.socket != *socket {
            return Err("Weapon hand/slot mismatch".into());
        }
        if !character
            .parts
            .iter()
            .any(|part| part.track == binding.track && part.effect.is_none())
        {
            return Err("Weapon mesh missing from attachment".into());
        }
        if !character
            .parts
            .iter()
            .any(|part| part.track == binding.track && part.effect.is_some())
            && !character
                .particles
                .iter()
                .any(|effect| effect.track == binding.track)
        {
            return Err("Super effect missing from weapon hand".into());
        }
        println!(
            "Hand OK: {} body {} item {} {:?} slot -> {} track {}",
            character.profession_name(),
            character.body_id,
            binding.item,
            binding.slot,
            binding.socket,
            binding.track
        );
    }
    if character
        .parts
        .iter()
        .filter(|part| part.effect.is_some())
        .any(|part| {
            !character
                .weapons
                .iter()
                .any(|weapon| weapon.track == part.track)
        })
        || character.particles.iter().any(|effect| {
            !character
                .weapons
                .iter()
                .any(|weapon| weapon.track == effect.track)
        })
    {
        return Err("Detached Super effect track".into());
    }
    Ok(())
}

pub fn movement(map: &Map, character: &Character, spawn: [i32; 2]) -> Result<()> {
    let world = map.project(spawn.map(|v| v as f32));
    let roundtrip = map.unproject(world);
    if roundtrip.map(|v| v.round() as i32) != spawn {
        return Err("Projection roundtrip failed".into());
    }
    let target = (-6..=6)
        .flat_map(|x| (-6..=6).map(move |y| [spawn[0] + x, spawn[1] + y]))
        .find(|p| *p != spawn && map.walkable(*p))
        .ok_or("No nearby movement test cell")?;
    for running in [false, true] {
        let mut reference = None;
        for fps in [5u64, 30, 60, 144, 240] {
            let mut player = Player::new(map, Some(spawn), character.step_durations())?;
            player.running = running;
            player.go(map, target);
            if !player.moving() {
                return Err("Asset-backed route was not created".into());
            }
            let mut last_instance = 0;
            let mut steps = Vec::new();
            let mut clock = SimulationClock::default();
            let mut previous = Duration::ZERO;
            let mut ticks = 0;
            'frames: for frame in 1..=fps * 30 {
                let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
                for _ in 0..clock.advance(now - previous) {
                    player.tick(STEP.as_secs_f32());
                    ticks += 1;
                    if player.action_instance != last_instance {
                        let expected = match (running, steps.len() % 2 == 1) {
                            (false, false) => Action::WalkLeft,
                            (false, true) => Action::WalkRight,
                            (true, false) => Action::RunLeft,
                            (true, true) => Action::RunRight,
                        };
                        if player.action != expected {
                            return Err("Movement did not alternate left/right actions".into());
                        }
                        last_instance = player.action_instance;
                        steps.push(player.action);
                    }
                    if !player.moving() {
                        break 'frames;
                    }
                }
                previous = now;
            }
            if player.cell() != target {
                return Err("Route did not reach destination".into());
            }
            if steps.len() < 2 {
                return Err("Movement check needs both foot actions".into());
            }
            let result = (ticks, steps);
            if let Some(reference) = &reference {
                if &result != reference {
                    return Err("Asset-backed movement cadence depends on redraw rate".into());
                }
            } else {
                reference = Some(result);
            }
        }
    }
    for action in Action::ALL {
        for part in &character.parts {
            for progress in [0.0, 0.5, 1.0] {
                let vertices = character.vertices(part, 0.0, action, 0.0, Some(progress));
                if vertices.is_empty()
                    || vertices
                        .iter()
                        .any(|(p, uv)| p.iter().chain(uv).any(|v| !v.is_finite()))
                {
                    return Err("Movement pose contains invalid geometry".into());
                }
            }
        }
    }
    let mut jump_reference = None;
    for fps in [5u64, 30, 60, 144, 240] {
        let mut player = Player::new(map, Some(spawn), character.step_durations())?;
        player.jump(map, target, character.duration(Action::Jump));
        if !player.moving() {
            return Err("Asset-backed jump rejected".into());
        }
        let mut peak = 0.0_f32;
        let mut clock = SimulationClock::default();
        let mut previous = Duration::ZERO;
        let mut ticks = 0;
        'frames: for frame in 1..=fps * 10 {
            let now = Duration::from_nanos(frame * 1_000_000_000 / fps);
            for _ in 0..clock.advance(now - previous) {
                player.tick(STEP.as_secs_f32());
                ticks += 1;
                peak = peak.max(player.height);
                if !player.moving() {
                    break 'frames;
                }
            }
            previous = now;
        }
        if peak <= 0.0
            || player.height != 0.0
            || !map.walkable(player.cell())
            || player.cell() == spawn
        {
            return Err("Jump/landing validation failed".into());
        }
        let result = (ticks, peak.to_bits(), player.cell());
        if let Some(reference) = &jump_reference {
            if &result != reference {
                return Err("Asset-backed jump timing depends on redraw rate".into());
            }
        } else {
            jump_reference = Some(result);
        }
    }
    println!(
        "Movement OK: original-map walk/run steps, jump arc/landing and all sixteen supported action poses; matching simulation timing at 5/30/60/144/240 FPS"
    );
    for action in Action::ALL {
        println!(
            "Action {} authored duration: {:.1} ms",
            action.catalog_id(),
            character.duration(action).as_secs_f64() * 1000.0
        );
    }
    Ok(())
}
