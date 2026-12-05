# Final fixed attributes for the original classes

First-life (non-reborn) reference values for the 5065 lab. Only the final fixed
allocation for each class is saved here, as requested; this is not a level-by-level
table. Column order is Strength, Agility, Vitality, Spirit.

| Class | Last fixed level | Strength | Agility | Vitality | Spirit | Free points at level 130 |
| --- | --- | --- | --- | --- | --- | --- |
| Trojan | 120 | 185 | 72 | 110 | 0 | 30 |
| Warrior | 120 | 245 | 75 | 47 | 0 | 30 |
| Archer | 120 | 74 | 256 | 37 | 0 | 30 |
| Fire Taoist | 120 | 0 | 75 | 47 | 245 | 30 |
| Water Taoist, promoted Water Saint | 110 | 0 | 65 | 47 | 225 | 60 |

After the fixed-stat cap, each additional level gives three unspent points:
`free points = 3 × (current level − fixed-stat cap)`. These are spendable points,
not extra automatic allocations. For a level-130 non-reborn Trojan, keep the
level-120 fixed values and add exactly 30 free points: 397 points in total.
Rebirth bonuses and manually spent points require separate accounting.

Water Saint is the classic level-110 exception. The shared Taoist data also has
a level-120 row (0,75,47,245), but that lookup row alone does not establish when
it is applied to a Water Saint. The native Water cutoff has not been exercised
in this lab; keep the promotion condition when implementing the progression rule.

## Sources and verification

The owner requested a web check. The development wiki documents
[AutoAllot.dat and its field order](https://conquer-online.github.io/wiki/files/content/autoallot.dat.html).
The original local client and supplied server both contain the same file:

```text
assets/5065/ini/AutoAllot.dat
private-validation/server-lab/native01/server/GameServer/ini/AutoAllot.dat
SHA-256: 7ae286139f9cd927e1178dd7ab998e08ec391a0fa0b828a67b89fc2a5d875d80
```

Its header contains nine historical profession entries and 120 levels, followed
by 16-byte records. Trojan, Warrior and shared Taoist rows above were decoded
directly from those original bytes. Archer uses the supplied native database's
`cq_point_allot`, profession 4, level 120; the historical binary table does not
contain profession 4, and its profession-3 entry is not treated as Archer.
The private VM's inspection capture records the native database rows.

The [published attribute table](https://github-wiki-see.page/m/asaadmohammed74/wiki_clone/wiki/Attribute-Points)
also indexes the Trojan level-120 row as Agility/Spirit/Strength/Vitality
`72 0 185 110`; this agrees with the local binary after column reordering.
The [classic-style first-life progression guide](https://co.keffahgroup.com/event?id=attribute-points)
describes the 120/Water-Saint-110 caps and three-point increments. That guide is
from a private server and is supporting context, not proof of this native
binary's behavior. The local decoded records establish the saved numeric values.

Do not infer the fixed allocation from an existing character whose level was
changed independently of its stats. The repair uses the verified original table
and gives exactly 30 free points at level 130. It changes only the character;
the complete server allocation table and frozen source corpus are preserved.

## Test[PM] maintenance

The requested repair was applied and independently read back from the live
database: level 130, the Trojan fixed values above, 30 unspent points and a CP
balance of 5,000,000. Native `cq_point_allot` also confirms the Trojan row
185,72,110,0. Current profession and rebirth are preserved;
this does not grant promotions or perform a rebirth. EXP is reset to zero for the
new level. The guarded helper backs up the exact character row before updating.

```powershell
./scripts/windows/control-private-vm.ps1 -Action NativeProgressInspect
./scripts/windows/control-private-vm.ps1 -Action NativeProgress
```

CPs are `cq_user.emoney`, not silver. Native MsgServer's loader at `0x456102`
checks the accompanying checksum through `0x4560e1` and `0x4560a5`:

```text
constants = [0x01c32094, 0x002f93c2, 0x009234d5]
chk_sum = (constants[emoney % 3] + account_id) XOR emoney
```

This is the legacy integrity formula recovered from the hash-identified native
server, not modern security. For account 3 and 5,000,000 CPs the checksum is
14,581,656. The helper validates the formula against existing nonzero native
balances, writes CPs and checksum together and checks every requested stat.
Backups/results remain private in the guest's `progress-*` directories.
The independent inspection capture is stored privately at
`private-validation/hyper-v/win81/progress-readback.png`. This verifies database
state; it is not a new game-session or English-dialog UI test.
