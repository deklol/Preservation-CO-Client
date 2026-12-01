# Native skill and equipment catalog

See [the command reference](server-admin.md) for all GM/PM commands and argument syntax.

Generated from the prepared native database and the original 5065 client. These are data limits, not a claim that every command or skill has been exercised live. No items or skills are granted by generating this file.

## Weapon proficiencies

The command is `/awardwskill <weapon type> <level>` (two l characters in `wskill`), not `/awardwskil`. Both supplied proficiency experience tables end at level 20. Legacy aliases are included because they occur in the client table; this does not prove an equipable weapon exists for each alias.

| Type | Client name | Maximum level | Command |
| --- | --- | --- | --- |
| 0 | Boxing | 20 | `/awardwskill 0 20` |
| 410 | Blade | 20 | `/awardwskill 410 20` |
| 420 | Sword | 20 | `/awardwskill 420 20` |
| 421 | Backsword | 20 | `/awardwskill 421 20` |
| 430 | Hook | 20 | `/awardwskill 430 20` |
| 440 | Whip | 20 | `/awardwskill 440 20` |
| 441 | Mace | 20 | `/awardwskill 441 20` |
| 450 | Axe | 20 | `/awardwskill 450 20` |
| 460 | Hammer | 20 | `/awardwskill 460 20` |
| 470 | Crutch | 20 | `/awardwskill 470 20` |
| 480 | Club | 20 | `/awardwskill 480 20` |
| 481 | Scepter | 20 | `/awardwskill 481 20` |
| 490 | Dagger | 20 | `/awardwskill 490 20` |
| 491 | Prod | 20 | `/awardwskill 491 20` |
| 492 | Fan | 20 | `/awardwskill 492 20` |
| 493 | Flute | 20 | `/awardwskill 493 20` |
| 510 | Glaive | 20 | `/awardwskill 510 20` |
| 511 | Saber | 20 | `/awardwskill 511 20` |
| 520 | Epee | 20 | `/awardwskill 520 20` |
| 521 | Zither | 20 | `/awardwskill 521 20` |
| 522 | Lute | 20 | `/awardwskill 522 20` |
| 530 | Poleaxe | 20 | `/awardwskill 530 20` |
| 540 | LongHammer | 20 | `/awardwskill 540 20` |
| 550 | Scythe | 20 | `/awardwskill 550 20` |
| 560 | Spear | 20 | `/awardwskill 560 20` |
| 562 | Pickaxe | 20 | `/awardwskill 562 20` |
| 570 | Spade | 20 | `/awardwskill 570 20` |
| 580 | Halberd | 20 | `/awardwskill 580 20` |
| 561 | Wand | 20 | `/awardwskill 561 20` |
| 500 | Bow | 20 | `/awardwskill 500 20` |
| 700 | Boxing | 20 | `/awardwskill 700 20` |
| 710 | Blade | 20 | `/awardwskill 710 20` |
| 720 | Sword | 20 | `/awardwskill 720 20` |
| 721 | MagicSword | 20 | `/awardwskill 721 20` |
| 730 | Hook | 20 | `/awardwskill 730 20` |
| 740 | Whip | 20 | `/awardwskill 740 20` |
| 741 | Mace | 20 | `/awardwskill 741 20` |
| 750 | Axe | 20 | `/awardwskill 750 20` |
| 760 | Hammer | 20 | `/awardwskill 760 20` |
| 770 | Crutch | 20 | `/awardwskill 770 20` |
| 780 | Club | 20 | `/awardwskill 780 20` |
| 781 | Scepter | 20 | `/awardwskill 781 20` |
| 790 | Dagger | 20 | `/awardwskill 790 20` |
| 791 | Prod | 20 | `/awardwskill 791 20` |
| 792 | Fan | 20 | `/awardwskill 792 20` |
| 793 | Flute | 20 | `/awardwskill 793 20` |
| 900 | Shield | 20 | `/awardwskill 900 20` |
| 422 | Other | 20 | `/awardwskill 422 20` |

## Magic skills

All 354 server types are listed, including NPC, monster and internal skills. Maximum means the stored server level, usually starting at 0. The command creates level 0 then advances; gaps or missing client records are flagged. Profession, weapon, rebirth, XP-state and target restrictions still apply. A listed spell is not necessarily usable by your current class.

| Type | Original English client name | Server levels | Maximum | Command | Client coverage |
| --- | --- | --- | --- | --- | --- |
| 1000 | Thunder | 0–4 | 4 | `/awardmagic 1000 4` | All server levels present |
| 1001 | Fire | 0–3 | 3 | `/awardmagic 1001 3` | All server levels present |
| 1002 | Tornado | 0–3 | 3 | `/awardmagic 1002 3` | All server levels present |
| 1005 | Cure | 0–4 | 4 | `/awardmagic 1005 4` | All server levels present |
| 1010 | Lightning | 0–0 | 0 | `/awardmagic 1010 0` | All server levels present |
| 1015 | Accuracy | 0–0 | 0 | `/awardmagic 1015 0` | All server levels present |
| 1020 | Shield | 0–0 | 0 | `/awardmagic 1020 0` | All server levels present |
| 1025 | Superman | 0–0 | 0 | `/awardmagic 1025 0` | All server levels present |
| 1040 | Roar | 0–0 | 0 | `/awardmagic 1040 0` | All server levels present |
| 1045 | FastBlade | 0–4 | 4 | `/awardmagic 1045 4` | All server levels present |
| 1046 | ScentSword | 0–4 | 4 | `/awardmagic 1046 4` | All server levels present |
| 1050 | Revive | 0–0 | 0 | `/awardmagic 1050 0` | All server levels present |
| 1051 | Dash | 0–0 | 0 | `/awardmagic 1051 0` | All server levels present |
| 1055 | HealingRain | 0–4 | 4 | `/awardmagic 1055 4` | All server levels present |
| 1075 | Invisibility | 0–4 | 4 | `/awardmagic 1075 4` | All server levels present |
| 1085 | StarofAccuracy | 0–4 | 4 | `/awardmagic 1085 4` | All server levels present |
| 1090 | MagicShield | 0–4 | 4 | `/awardmagic 1090 4` | All server levels present |
| 1095 | Stigma | 0–4 | 4 | `/awardmagic 1095 4` | All server levels present |
| 1100 | Pray | 0–0 | 0 | `/awardmagic 1100 0` | All server levels present |
| 1105 | Restore | 0–0 | 0 | `/awardmagic 1105 0` | All server levels present |
| 1110 | Cyclone | 0–0 | 0 | `/awardmagic 1110 0` | All server levels present |
| 1115 | Hercules | 0–4 | 4 | `/awardmagic 1115 4` | All server levels present |
| 1120 | FireCircle | 0–3 | 3 | `/awardmagic 1120 3` | All server levels present |
| 1125 | Volcano | 0–0 | 0 | `/awardmagic 1125 0` | All server levels present |
| 1150 | FireRing | 0–7 | 7 | `/awardmagic 1150 7` | All server levels present |
| 1160 | Bomb | 0–3 | 3 | `/awardmagic 1160 3` | All server levels present |
| 1165 | FireofHell | 0–3 | 3 | `/awardmagic 1165 3` | All server levels present |
| 1170 | Nectar | 0–4 | 4 | `/awardmagic 1170 4` | All server levels present |
| 1175 | AdvancedCure | 0–4 | 4 | `/awardmagic 1175 4` | All server levels present |
| 1180 | FireMeteor | 0–7 | 7 | `/awardmagic 1180 7` | All server levels present |
| 1190 | SpiritHealing | 0–2 | 2 | `/awardmagic 1190 2` | All server levels present |
| 1195 | Meditation | 0–2 | 2 | `/awardmagic 1195 2` | All server levels present |
| 1250 | WideStrike | 0–9 | 9 | `/awardmagic 1250 9` | All server levels present |
| 1260 | SpeedGun | 0–9 | 9 | `/awardmagic 1260 9` | All server levels present |
| 1270 | Golem | 0–7 | 7 | `/awardmagic 1270 7` | All server levels present |
| 1280 | WaterElf | 0–8 | 8 | `/awardmagic 1280 8` | All server levels present |
| 1290 | Penetration | 0–9 | 9 | `/awardmagic 1290 9` | All server levels present |
| 1300 | Halt | 0–9 | 9 | `/awardmagic 1300 9` | All server levels present |
| 1320 | FlyingMoon | 0–2 | 2 | `/awardmagic 1320 2` | All server levels present |
| 1350 | DivineHare | 0–4 | 4 | `/awardmagic 1350 4` | All server levels present |
| 1360 | NightDevil | 0–4 | 4 | `/awardmagic 1360 4` | All server levels present |
| 1380 | Dance2 | 0–0 | 0 | `/awardmagic 1380 0` | All server levels present |
| 1385 | Dance3 | 0–0 | 0 | `/awardmagic 1385 0` | All server levels present |
| 1390 | Dance4 | 0–0 | 0 | `/awardmagic 1390 0` | All server levels present |
| 1395 | Dance5 | 0–0 | 0 | `/awardmagic 1395 0` | All server levels present |
| 1400 | Dance6 | 0–0 | 0 | `/awardmagic 1400 0` | All server levels present |
| 1405 | Dance7 | 0–0 | 0 | `/awardmagic 1405 0` | All server levels present |
| 1410 | Dance8 | 0–0 | 0 | `/awardmagic 1410 0` | All server levels present |
| 3000 | Fire | 0–0 | 0 | `/awardmagic 3000 0` | All server levels present |
| 3001 | WingedSnakeMsgr | 0–0 | 0 | `/awardmagic 3001 0` | All server levels present |
| 3002 | BanditMessenger | 0–0 | 0 | `/awardmagic 3002 0` | All server levels present |
| 3003 | BanditMessenger | 0–0 | 0 | `/awardmagic 3003 0` | All server levels present |
| 3004 | ElfMessenger | 0–0 | 0 | `/awardmagic 3004 0` | All server levels present |
| 3005 | MonkeyMessenger | 0–0 | 0 | `/awardmagic 3005 0` | All server levels present |
| 3006 | GiantApeMsgr | 0–0 | 0 | `/awardmagic 3006 0` | All server levels present |
| 3007 | ThunderApeMsgr | 0–0 | 0 | `/awardmagic 3007 0` | All server levels present |
| 3008 | SnakemanMsgr | 0–0 | 0 | `/awardmagic 3008 0` | All server levels present |
| 3009 | SandMonsterMsgr | 0–0 | 0 | `/awardmagic 3009 0` | All server levels present |
| 3010 | HillMonsterMsgr | 0–0 | 0 | `/awardmagic 3010 0` | All server levels present |
| 3011 | RockMonsterMsgr | 0–0 | 0 | `/awardmagic 3011 0` | All server levels present |
| 3012 | BladeGhostMsgr | 0–0 | 0 | `/awardmagic 3012 0` | All server levels present |
| 3013 | BirdmanMsgr | 0–0 | 0 | `/awardmagic 3013 0` | All server levels present |
| 3014 | HawMsgr | 0–0 | 0 | `/awardmagic 3014 0` | All server levels present |
| 3015 | BanditMessenger | 0–0 | 0 | `/awardmagic 3015 0` | All server levels present |
| 3016 | BatMessenger | 0–0 | 0 | `/awardmagic 3016 0` | All server levels present |
| 3017 | BloodyBatMsgr | 0–0 | 0 | `/awardmagic 3017 0` | All server levels present |
| 3018 | BullMessenger | 0–0 | 0 | `/awardmagic 3018 0` | All server levels present |
| 3019 | DevilMessenger | 0–0 | 0 | `/awardmagic 3019 0` | All server levels present |
| 3050 | CruelShade | 0–3 | 3 | `/awardmagic 3050 3` | All server levels present |
| 3080 | Dodge | 0–2 | 2 | `/awardmagic 3080 2` | All server levels present |
| 3090 | Pervade | 0–5 | 5 | `/awardmagic 3090 5` | All server levels present |
| 3091 | Pervade21 | 0–0 | 0 | `/awardmagic 3091 0` | All server levels present |
| 3092 | Pervade22 | 0–0 | 0 | `/awardmagic 3092 0` | All server levels present |
| 3093 | Pervade23 | 0–0 | 0 | `/awardmagic 3093 0` | All server levels present |
| 3095 | Pervade31 | 0–0 | 0 | `/awardmagic 3095 0` | All server levels present |
| 3096 | Pervade32 | 0–0 | 0 | `/awardmagic 3096 0` | All server levels present |
| 3097 | Pervade33 | 0–0 | 0 | `/awardmagic 3097 0` | All server levels present |
| 3099 | Pervade41 | 0–0 | 0 | `/awardmagic 3099 0` | All server levels present |
| 3100 | Pervade42 | 0–0 | 0 | `/awardmagic 3100 0` | All server levels present |
| 3101 | Pervade43 | 0–0 | 0 | `/awardmagic 3101 0` | All server levels present |
| 3103 | Pervade51 | 0–0 | 0 | `/awardmagic 3103 0` | All server levels present |
| 3104 | Pervade52 | 0–0 | 0 | `/awardmagic 3104 0` | All server levels present |
| 3105 | Pervade53 | 0–0 | 0 | `/awardmagic 3105 0` | All server levels present |
| 3106 | Pervade24 | 0–0 | 0 | `/awardmagic 3106 0` | All server levels present |
| 3107 | Pervade34 | 0–0 | 0 | `/awardmagic 3107 0` | All server levels present |
| 3108 | Pervade44 | 0–0 | 0 | `/awardmagic 3108 0` | All server levels present |
| 3109 | Pervade54 | 0–0 | 0 | `/awardmagic 3109 0` | All server levels present |
| 3191 | Pervade1 | 0–0 | 0 | `/awardmagic 3191 0` | All server levels present |
| 3192 | Pervade2 | 0–0 | 0 | `/awardmagic 3192 0` | All server levels present |
| 3193 | Pervade3 | 0–0 | 0 | `/awardmagic 3193 0` | All server levels present |
| 3206 | Pervade4 | 0–0 | 0 | `/awardmagic 3206 0` | All server levels present |
| 3291 | Pervade11 | 0–0 | 0 | `/awardmagic 3291 0` | All server levels present |
| 3292 | Pervade12 | 0–0 | 0 | `/awardmagic 3292 0` | All server levels present |
| 3293 | Pervade13 | 0–0 | 0 | `/awardmagic 3293 0` | All server levels present |
| 3306 | Pervade14 | 0–0 | 0 | `/awardmagic 3306 0` | All server levels present |
| 3310 | CuteBunny | 0–0 | 0 | `/awardmagic 3310 0` | All server levels present |
| 3312 | CuteBunny | 0–0 | 0 | `/awardmagic 3312 0` | All server levels present |
| 3320 | tuzi | 0–0 | 0 | `/awardmagic 3320 0` | All server levels present |
| 3321 | Piglet | 0–0 | 0 | `/awardmagic 3321 0` | All server levels present |
| 3322 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 3322 0` | Missing client levels; do not assume usable |
| 3323 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 3323 0` | Missing client levels; do not assume usable |
| 3324 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 3324 0` | Missing client levels; do not assume usable |
| 4000 | SummonGuard | 0–3 | 3 | `/awardmagic 4000 3` | All server levels present |
| 4010 | SummonBat | 0–3 | 3 | `/awardmagic 4010 3` | All server levels present |
| 4020 | SummonBatBoss | 0–3 | 3 | `/awardmagic 4020 3` | All server levels present |
| 4030 | StandinBat | 0–0 | 0 | `/awardmagic 4030 0` | All server levels present |
| 4040 | BloodyBat | 0–0 | 0 | `/awardmagic 4040 0` | All server levels present |
| 4050 | BloodyBat | 0–3 | 3 | `/awardmagic 4050 3` | All server levels present |
| 4060 | FireEvil | 0–3 | 3 | `/awardmagic 4060 3` | All server levels present |
| 4070 | Skeleton | 0–3 | 3 | `/awardmagic 4070 3` | All server levels present |
| 4075 | HellGuardian | 0–0 | 0 | `/awardmagic 4075 0` | All server levels present |
| 4076 | GuardingSiren | 0–0 | 0 | `/awardmagic 4076 0` | All server levels present |
| 5000 | FreezingArrow | 0–0 | 0 | `/awardmagic 5000 0` | All server levels present |
| 5001 | SpeedLightning | 0–0 | 0 | `/awardmagic 5001 0` | All server levels present |
| 5002 | PoisonousArrows | 0–0 | 0 | `/awardmagic 5002 0` | All server levels present |
| 5010 | Snow | 0–9 | 9 | `/awardmagic 5010 9` | All server levels present |
| 5020 | StrandedMonster | 0–9 | 9 | `/awardmagic 5020 9` | All server levels present |
| 5030 | Phoenix | 0–9 | 9 | `/awardmagic 5030 9` | All server levels present |
| 5040 | Boom | 0–9 | 9 | `/awardmagic 5040 9` | All server levels present |
| 5050 | Boreas | 0–9 | 9 | `/awardmagic 5050 9` | All server levels present |
| 5100 | IronShirt | 0–0 | 0 | `/awardmagic 5100 0` | All server levels present |
| 5101 | IronShirt1 | 0–0 | 0 | `/awardmagic 5101 0` | All server levels present |
| 5102 | IronShirt2 | 0–0 | 0 | `/awardmagic 5102 0` | All server levels present |
| 5103 | IronShirt3 | 0–0 | 0 | `/awardmagic 5103 0` | All server levels present |
| 5104 | IronShirt4 | 0–0 | 0 | `/awardmagic 5104 0` | All server levels present |
| 5105 | IronShirt5 | 0–0 | 0 | `/awardmagic 5105 0` | All server levels present |
| 5106 | IronShirt6 | 0–0 | 0 | `/awardmagic 5106 0` | All server levels present |
| 5107 | IronShirt7 | 0–0 | 0 | `/awardmagic 5107 0` | All server levels present |
| 5108 | IronShirt8 | 0–0 | 0 | `/awardmagic 5108 0` | All server levels present |
| 5109 | IronShirt9 | 0–0 | 0 | `/awardmagic 5109 0` | All server levels present |
| 5110 | IronShirt10 | 0–0 | 0 | `/awardmagic 5110 0` | All server levels present |
| 5111 | IronShirt11 | 0–0 | 0 | `/awardmagic 5111 0` | All server levels present |
| 5112 | IronShirt12 | 0–0 | 0 | `/awardmagic 5112 0` | All server levels present |
| 5113 | IronShirt13 | 0–0 | 0 | `/awardmagic 5113 0` | All server levels present |
| 5114 | IronShirt14 | 0–0 | 0 | `/awardmagic 5114 0` | All server levels present |
| 5115 | IronShirt15 | 0–0 | 0 | `/awardmagic 5115 0` | All server levels present |
| 5116 | IronShirt16 | 0–0 | 0 | `/awardmagic 5116 0` | All server levels present |
| 5117 | IronShirt17 | 0–0 | 0 | `/awardmagic 5117 0` | All server levels present |
| 5118 | IronShirt18 | 0–0 | 0 | `/awardmagic 5118 0` | All server levels present |
| 5119 | IronShirt19 | 0–0 | 0 | `/awardmagic 5119 0` | All server levels present |
| 5120 | IronShirt20 | 0–0 | 0 | `/awardmagic 5120 0` | All server levels present |
| 5121 | IronShirt21 | 0–0 | 0 | `/awardmagic 5121 0` | All server levels present |
| 5122 | IronShirt22 | 0–0 | 0 | `/awardmagic 5122 0` | All server levels present |
| 5123 | IronShirt23 | 0–0 | 0 | `/awardmagic 5123 0` | All server levels present |
| 5124 | IronShirt24 | 0–0 | 0 | `/awardmagic 5124 0` | All server levels present |
| 5125 | IronShirt25 | 0–0 | 0 | `/awardmagic 5125 0` | All server levels present |
| 5126 | IronShirt26 | 0–0 | 0 | `/awardmagic 5126 0` | All server levels present |
| 5127 | IronShirt27 | 0–0 | 0 | `/awardmagic 5127 0` | All server levels present |
| 5128 | IronShirt28 | 0–0 | 0 | `/awardmagic 5128 0` | All server levels present |
| 5129 | IronShirt29 | 0–0 | 0 | `/awardmagic 5129 0` | All server levels present |
| 7000 | Seizer | 0–9 | 9 | `/awardmagic 7000 9` | All server levels present |
| 7010 | Earthquake | 0–9 | 9 | `/awardmagic 7010 9` | All server levels present |
| 7020 | Rage | 0–9 | 9 | `/awardmagic 7020 9` | All server levels present |
| 7030 | Celestial | 0–9 | 9 | `/awardmagic 7030 9` | All server levels present |
| 7040 | Roamer | 0–9 | 9 | `/awardmagic 7040 9` | All server levels present |
| 7100 | Seizer0 | 0–0 | 0 | `/awardmagic 7100 0` | All server levels present |
| 7101 | Seizer1 | 0–0 | 0 | `/awardmagic 7101 0` | All server levels present |
| 7102 | Seizer2 | 0–0 | 0 | `/awardmagic 7102 0` | All server levels present |
| 7103 | Seizer3 | 0–0 | 0 | `/awardmagic 7103 0` | All server levels present |
| 7104 | Seizer4 | 0–0 | 0 | `/awardmagic 7104 0` | All server levels present |
| 7105 | Seizer5 | 0–0 | 0 | `/awardmagic 7105 0` | All server levels present |
| 7106 | Seizer6 | 0–0 | 0 | `/awardmagic 7106 0` | All server levels present |
| 7107 | Seizer7 | 0–0 | 0 | `/awardmagic 7107 0` | All server levels present |
| 7108 | Seizer8 | 0–0 | 0 | `/awardmagic 7108 0` | All server levels present |
| 7109 | Seizer9 | 0–0 | 0 | `/awardmagic 7109 0` | All server levels present |
| 7130 | Poison10 | 0–0 | 0 | `/awardmagic 7130 0` | All server levels present |
| 7131 | Poison11 | 0–0 | 0 | `/awardmagic 7131 0` | All server levels present |
| 7132 | Poison12 | 0–0 | 0 | `/awardmagic 7132 0` | All server levels present |
| 7133 | Poison13 | 0–0 | 0 | `/awardmagic 7133 0` | All server levels present |
| 7134 | Poison14 | 0–0 | 0 | `/awardmagic 7134 0` | All server levels present |
| 7135 | Poison15 | 0–0 | 0 | `/awardmagic 7135 0` | All server levels present |
| 7136 | Poison16 | 0–0 | 0 | `/awardmagic 7136 0` | All server levels present |
| 7137 | Poison17 | 0–0 | 0 | `/awardmagic 7137 0` | All server levels present |
| 7138 | Poison18 | 0–0 | 0 | `/awardmagic 7138 0` | All server levels present |
| 7139 | Poison19 | 0–0 | 0 | `/awardmagic 7139 0` | All server levels present |
| 8000 | RapidFire | 0–5 | 5 | `/awardmagic 8000 5` | All server levels present |
| 8001 | Scatter | 0–5 | 5 | `/awardmagic 8001 5` | All server levels present |
| 8002 | Fly | 0–0 | 0 | `/awardmagic 8002 0` | All server levels present |
| 8003 | Fly | 0–1 | 1 | `/awardmagic 8003 1` | All server levels present |
| 8030 | ArrowRain | 0–0 | 0 | `/awardmagic 8030 0` | All server levels present |
| 8031 | Scatter2 | 0–0 | 0 | `/awardmagic 8031 0` | All server levels present |
| 8032 | Scatter3 | 0–0 | 0 | `/awardmagic 8032 0` | All server levels present |
| 8033 | Scatter4 | 0–0 | 0 | `/awardmagic 8033 0` | All server levels present |
| 8034 | Scatter5 | 0–0 | 0 | `/awardmagic 8034 0` | All server levels present |
| 8035 | Scatter6 | 0–0 | 0 | `/awardmagic 8035 0` | All server levels present |
| 8036 | Guard&#96;sSpell | 0–0 | 0 | `/awardmagic 8036 0` | All server levels present |
| 8040 | Turkey | 0–0 | 0 | `/awardmagic 8040 0` | All server levels present |
| 8041 | StoneMonster | 0–0 | 0 | `/awardmagic 8041 0` | All server levels present |
| 8042 | FireSnake | 0–0 | 0 | `/awardmagic 8042 0` | All server levels present |
| 8043 | RoaringApe | 0–0 | 0 | `/awardmagic 8043 0` | All server levels present |
| 8044 | SandMonster | 0–0 | 0 | `/awardmagic 8044 0` | All server levels present |
| 8046 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8046 0` | Missing client levels; do not assume usable |
| 8047 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8047 0` | Missing client levels; do not assume usable |
| 8048 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8048 0` | Missing client levels; do not assume usable |
| 8049 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8049 0` | Missing client levels; do not assume usable |
| 8050 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8050 0` | Missing client levels; do not assume usable |
| 8051 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8051 0` | Missing client levels; do not assume usable |
| 8052 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8052 0` | Missing client levels; do not assume usable |
| 8053 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8053 0` | Missing client levels; do not assume usable |
| 8054 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8054 0` | Missing client levels; do not assume usable |
| 8055 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8055 0` | Missing client levels; do not assume usable |
| 8056 | EasterRooster | 0–0 | 0 | `/awardmagic 8056 0` | All server levels present |
| 8057 | EasterRooster | 0–0 | 0 | `/awardmagic 8057 0` | All server levels present |
| 8058 | EasterRooster | 0–0 | 0 | `/awardmagic 8058 0` | All server levels present |
| 8059 | EasterRooster | 0–0 | 0 | `/awardmagic 8059 0` | All server levels present |
| 8066 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8066 0` | Missing client levels; do not assume usable |
| 8067 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8067 0` | Missing client levels; do not assume usable |
| 8068 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8068 0` | Missing client levels; do not assume usable |
| 8080 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8080 0` | Missing client levels; do not assume usable |
| 8081 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8081 0` | Missing client levels; do not assume usable |
| 8082 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8082 0` | Missing client levels; do not assume usable |
| 8083 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8083 0` | Missing client levels; do not assume usable |
| 8084 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8084 0` | Missing client levels; do not assume usable |
| 8085 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8085 0` | Missing client levels; do not assume usable |
| 8086 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8086 0` | Missing client levels; do not assume usable |
| 8087 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8087 0` | Missing client levels; do not assume usable |
| 8088 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8088 0` | Missing client levels; do not assume usable |
| 8089 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8089 0` | Missing client levels; do not assume usable |
| 8090 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8090 0` | Missing client levels; do not assume usable |
| 8091 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8091 0` | Missing client levels; do not assume usable |
| 8092 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8092 0` | Missing client levels; do not assume usable |
| 8096 | ElfKing | 0–0 | 0 | `/awardmagic 8096 0` | All server levels present |
| 8097 | BloodyBat | 0–0 | 0 | `/awardmagic 8097 0` | All server levels present |
| 8098 | HillMonsterKing | 0–0 | 0 | `/awardmagic 8098 0` | All server levels present |
| 8099 | BirdKing | 0–0 | 0 | `/awardmagic 8099 0` | All server levels present |
| 8100 | WingedSnakeKing | 0–0 | 0 | `/awardmagic 8100 0` | All server levels present |
| 8101 | BlueCooer | 0–0 | 0 | `/awardmagic 8101 0` | All server levels present |
| 8102 | Wraith | 0–0 | 0 | `/awardmagic 8102 0` | All server levels present |
| 8103 | Eidolon | 0–0 | 0 | `/awardmagic 8103 0` | All server levels present |
| 8110 | Temptress | 0–0 | 0 | `/awardmagic 8110 0` | All server levels present |
| 8111 | Siren | 0–0 | 0 | `/awardmagic 8111 0` | All server levels present |
| 8112 | BlueCock | 0–0 | 0 | `/awardmagic 8112 0` | All server levels present |
| 8113 | MagentaCock | 0–0 | 0 | `/awardmagic 8113 0` | All server levels present |
| 8114 | FishA | 0–0 | 0 | `/awardmagic 8114 0` | All server levels present |
| 8115 | BrownCock | 0–0 | 0 | `/awardmagic 8115 0` | All server levels present |
| 8116 | Wraith | 0–0 | 0 | `/awardmagic 8116 0` | All server levels present |
| 8117 | PurpleRooster | 0–0 | 0 | `/awardmagic 8117 0` | All server levels present |
| 8118 | SandMonster | 0–0 | 0 | `/awardmagic 8118 0` | All server levels present |
| 8119 | RoaringApe | 0–0 | 0 | `/awardmagic 8119 0` | All server levels present |
| 8120 | Cateran | 0–0 | 0 | `/awardmagic 8120 0` | All server levels present |
| 8121 | FireSnake | 0–0 | 0 | `/awardmagic 8121 0` | All server levels present |
| 8122 | StoneMonster | 0–0 | 0 | `/awardmagic 8122 0` | All server levels present |
| 8123 | Turkey | 0–0 | 0 | `/awardmagic 8123 0` | All server levels present |
| 8124 | Snakeman | 0–0 | 0 | `/awardmagic 8124 0` | All server levels present |
| 8125 | BullDevil | 0–0 | 0 | `/awardmagic 8125 0` | All server levels present |
| 8126 | FishB | 0–0 | 0 | `/awardmagic 8126 0` | All server levels present |
| 8127 | Eidolon | 0–0 | 0 | `/awardmagic 8127 0` | All server levels present |
| 8128 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8128 0` | Missing client levels; do not assume usable |
| 8129 | KungFuBunny | 0–0 | 0 | `/awardmagic 8129 0` | All server levels present |
| 8130 | Pheasant | 0–0 | 0 | `/awardmagic 8130 0` | All server levels present |
| 8131 | TurtleDove | 0–0 | 0 | `/awardmagic 8131 0` | All server levels present |
| 8132 | Robin | 0–0 | 0 | `/awardmagic 8132 0` | All server levels present |
| 8133 | Apparition | 0–0 | 0 | `/awardmagic 8133 0` | All server levels present |
| 8134 | WingedSnake | 0–0 | 0 | `/awardmagic 8134 0` | All server levels present |
| 8135 | Bandit | 0–0 | 0 | `/awardmagic 8135 0` | All server levels present |
| 8136 | Ratling | 0–0 | 0 | `/awardmagic 8136 0` | All server levels present |
| 8200 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8200 0` | Missing client levels; do not assume usable |
| 8201 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8201 0` | Missing client levels; do not assume usable |
| 8202 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8202 0` | Missing client levels; do not assume usable |
| 8203 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8203 0` | Missing client levels; do not assume usable |
| 8204 | PinkPiglet | 0–0 | 0 | `/awardmagic 8204 0` | All server levels present |
| 8210 | PinkPiglet | 0–0 | 0 | `/awardmagic 8210 0` | All server levels present |
| 8211 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8211 0` | Missing client levels; do not assume usable |
| 8212 | yishe | 0–0 | 0 | `/awardmagic 8212 0` | All server levels present |
| 8213 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8213 0` | Missing client levels; do not assume usable |
| 8214 | ChristmasElf | 0–0 | 0 | `/awardmagic 8214 0` | All server levels present |
| 8215 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8215 0` | Missing client levels; do not assume usable |
| 8216 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8216 0` | Missing client levels; do not assume usable |
| 8217 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8217 0` | Missing client levels; do not assume usable |
| 8218 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8218 0` | Missing client levels; do not assume usable |
| 8219 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8219 0` | Missing client levels; do not assume usable |
| 8220 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8220 0` | Missing client levels; do not assume usable |
| 8221 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8221 0` | Missing client levels; do not assume usable |
| 8222 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8222 0` | Missing client levels; do not assume usable |
| 8223 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8223 0` | Missing client levels; do not assume usable |
| 8225 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8225 0` | Missing client levels; do not assume usable |
| 8226 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 8226 0` | Missing client levels; do not assume usable |
| 9000 | Intensify | 0–3 | 3 | `/awardmagic 9000 3` | All server levels present |
| 9876 | Bless | 0–0 | 0 | `/awardmagic 9876 0` | All server levels present |
| 10010 | Poison0 | 0–0 | 0 | `/awardmagic 10010 0` | All server levels present |
| 10011 | Poison1 | 0–0 | 0 | `/awardmagic 10011 0` | All server levels present |
| 10012 | Poison2 | 0–0 | 0 | `/awardmagic 10012 0` | All server levels present |
| 10013 | Poison3 | 0–0 | 0 | `/awardmagic 10013 0` | All server levels present |
| 10015 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 10015 0` | Missing client levels; do not assume usable |
| 10016 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 10016 0` | Missing client levels; do not assume usable |
| 10017 | No client entry (server/internal) | 0–0 | 0 | `/awardmagic 10017 0` | Missing client levels; do not assume usable |
| 10020 | Bolt0 | 0–0 | 0 | `/awardmagic 10020 0` | All server levels present |
| 10021 | Bolt1 | 0–0 | 0 | `/awardmagic 10021 0` | All server levels present |
| 10022 | Bolt2 | 0–0 | 0 | `/awardmagic 10022 0` | All server levels present |
| 10023 | Bolt3 | 0–0 | 0 | `/awardmagic 10023 0` | All server levels present |
| 10030 | Bolt10 | 0–0 | 0 | `/awardmagic 10030 0` | All server levels present |
| 10031 | Bolt11 | 0–0 | 0 | `/awardmagic 10031 0` | All server levels present |
| 10032 | Bolt12 | 0–0 | 0 | `/awardmagic 10032 0` | All server levels present |
| 10033 | Bolt13 | 0–0 | 0 | `/awardmagic 10033 0` | All server levels present |
| 10040 | Bolt20 | 0–0 | 0 | `/awardmagic 10040 0` | All server levels present |
| 10041 | Bolt21 | 0–0 | 0 | `/awardmagic 10041 0` | All server levels present |
| 10042 | Bolt22 | 0–0 | 0 | `/awardmagic 10042 0` | All server levels present |
| 10043 | Bolt23 | 0–0 | 0 | `/awardmagic 10043 0` | All server levels present |
| 10050 | ArrowStorm0 | 0–0 | 0 | `/awardmagic 10050 0` | All server levels present |
| 10051 | ArrowStorm11 | 0–0 | 0 | `/awardmagic 10051 0` | All server levels present |
| 10052 | ArrowStorm21 | 0–0 | 0 | `/awardmagic 10052 0` | All server levels present |
| 10053 | ArrowStorm31 | 0–0 | 0 | `/awardmagic 10053 0` | All server levels present |
| 10060 | ArrowStorm10 | 0–0 | 0 | `/awardmagic 10060 0` | All server levels present |
| 10061 | ArrowStorm11 | 0–0 | 0 | `/awardmagic 10061 0` | All server levels present |
| 10062 | ArrowStorm12 | 0–0 | 0 | `/awardmagic 10062 0` | All server levels present |
| 10063 | ArrowStorm13 | 0–0 | 0 | `/awardmagic 10063 0` | All server levels present |
| 10070 | ArrowStorm20 | 0–0 | 0 | `/awardmagic 10070 0` | All server levels present |
| 10071 | ArrowStorm21 | 0–0 | 0 | `/awardmagic 10071 0` | All server levels present |
| 10072 | ArrowStorm22 | 0–0 | 0 | `/awardmagic 10072 0` | All server levels present |
| 10073 | ArrowStorm23 | 0–0 | 0 | `/awardmagic 10073 0` | All server levels present |
| 10080 | ArrowStorm30 | 0–0 | 0 | `/awardmagic 10080 0` | All server levels present |
| 10081 | ArrowStorm31 | 0–0 | 0 | `/awardmagic 10081 0` | All server levels present |
| 10082 | ArrowStorm32 | 0–0 | 0 | `/awardmagic 10082 0` | All server levels present |
| 10083 | ArrowStorm33 | 0–0 | 0 | `/awardmagic 10083 0` | All server levels present |
| 10100 | Rocket0 | 0–0 | 0 | `/awardmagic 10100 0` | All server levels present |
| 10101 | Rocket1 | 0–0 | 0 | `/awardmagic 10101 0` | All server levels present |
| 10102 | Rocket2 | 0–0 | 0 | `/awardmagic 10102 0` | All server levels present |
| 10103 | Rocket3 | 0–0 | 0 | `/awardmagic 10103 0` | All server levels present |
| 10110 | Rocket10 | 0–0 | 0 | `/awardmagic 10110 0` | All server levels present |
| 10111 | Rocket11 | 0–0 | 0 | `/awardmagic 10111 0` | All server levels present |
| 10112 | Rocket12 | 0–0 | 0 | `/awardmagic 10112 0` | All server levels present |
| 10113 | Rocket13 | 0–0 | 0 | `/awardmagic 10113 0` | All server levels present |
| 10120 | Rocket20 | 0–0 | 0 | `/awardmagic 10120 0` | All server levels present |
| 10121 | Rocket21 | 0–0 | 0 | `/awardmagic 10121 0` | All server levels present |
| 10122 | Rocket22 | 0–0 | 0 | `/awardmagic 10122 0` | All server levels present |
| 10123 | Rocket23 | 0–0 | 0 | `/awardmagic 10123 0` | All server levels present |
| 10130 | Rocket30 | 0–0 | 0 | `/awardmagic 10130 0` | All server levels present |
| 10131 | Rocket31 | 0–0 | 0 | `/awardmagic 10131 0` | All server levels present |
| 10132 | Rocket32 | 0–0 | 0 | `/awardmagic 10132 0` | All server levels present |
| 10133 | Rocket33 | 0–0 | 0 | `/awardmagic 10133 0` | All server levels present |
| 10140 | Rocket40 | 0–0 | 0 | `/awardmagic 10140 0` | All server levels present |
| 10141 | Rocket41 | 0–0 | 0 | `/awardmagic 10141 0` | All server levels present |
| 10142 | Rocket42 | 0–0 | 0 | `/awardmagic 10142 0` | All server levels present |
| 10143 | Rocket43 | 0–0 | 0 | `/awardmagic 10143 0` | All server levels present |
| 10150 | Rocket50 | 0–0 | 0 | `/awardmagic 10150 0` | All server levels present |
| 10151 | Rocket51 | 0–0 | 0 | `/awardmagic 10151 0` | All server levels present |
| 10152 | Rocket52 | 0–0 | 0 | `/awardmagic 10152 0` | All server levels present |
| 10153 | Rocket53 | 0–0 | 0 | `/awardmagic 10153 0` | All server levels present |
| 10160 | Rocket60 | 0–0 | 0 | `/awardmagic 10160 0` | All server levels present |
| 10161 | Rocket61 | 0–0 | 0 | `/awardmagic 10161 0` | All server levels present |
| 10162 | Rocket62 | 0–0 | 0 | `/awardmagic 10162 0` | All server levels present |
| 10163 | Rocket63 | 0–0 | 0 | `/awardmagic 10163 0` | All server levels present |
| 10170 | Rocket70 | 0–0 | 0 | `/awardmagic 10170 0` | All server levels present |
| 10171 | Rocket71 | 0–0 | 0 | `/awardmagic 10171 0` | All server levels present |
| 10172 | Rocket72 | 0–0 | 0 | `/awardmagic 10172 0` | All server levels present |
| 10173 | Rocket73 | 0–0 | 0 | `/awardmagic 10173 0` | All server levels present |
| 10180 | Rocket80 | 0–0 | 0 | `/awardmagic 10180 0` | All server levels present |
| 10181 | Rocket81 | 0–0 | 0 | `/awardmagic 10181 0` | All server levels present |
| 10182 | Rocket82 | 0–0 | 0 | `/awardmagic 10182 0` | All server levels present |
| 10183 | Rocket83 | 0–0 | 0 | `/awardmagic 10183 0` | All server levels present |
| 10200 | Poison | 0–0 | 0 | `/awardmagic 10200 0` | All server levels present |
| 10201 | Cure | 0–0 | 0 | `/awardmagic 10201 0` | All server levels present |
| 10202 | Meditation | 0–0 | 0 | `/awardmagic 10202 0` | All server levels present |
| 10203 | MagicShield | 0–0 | 0 | `/awardmagic 10203 0` | All server levels present |

## Highest-level Super equipment by family

`/awarditem <item type ID>` accepts **one argument only**. Base commands grant Super quality with default attributes. The two action columns instead create **Super +12, two filled sockets, -7% damage blessing and +255 HP enchantment**, using native item creation. Physical = two Super Dragon Gems (13/13); caster = two Super Phoenix Gems (3/3). These actions must first be installed using the guarded helper in [the command reference](server-admin.md#upgraded-equipment), then reloaded. No extended `/awarditem` syntax exists.

Every entry exists in both the native database and original client. Selection is the highest required level in each equipment family, quality digit 9 (Super); equal-level ties prefer the higher type ID. Requirements use native profession codes. This does not bypass equip requirements or determine the best gems for every build.

| Family | Client name | Level | Profession | Super base command | Fully upgraded physical | Fully upgraded caster | +12 data |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 111 | ConquestHelmet | 120 | 25 | `/awarditem 111109` | `/action 1900000222` | `/action 1900000223` | 111100 |
| 113 | PhoenixHat | 120 | 45 | `/awarditem 113109` | `/action 1900000226` | `/action 1900000227` | 113100 |
| 114 | UltimateCap | 120 | 190 | `/awarditem 114109` | `/action 1900000228` | `/action 1900000229` | 114100 |
| 117 | Untranslated client item 117109 | 120 | 0 | `/awarditem 117109` | `/action 1900000234` | `/action 1900000235` | 117100 |
| 118 | MagicCoronet | 120 | 15 | `/awarditem 118109` | `/action 1900000236` | `/action 1900000237` | 118100 |
| 120 | Tornado | 130 | 0 | `/awarditem 120249` | `/action 1900000240` | `/action 1900000241` | 120240 |
| 121 | Sunshine | 126 | 190 | `/awarditem 121249` | `/action 1900000242` | `/action 1900000243` | 121240 |
| 130 | ConquestArmor | 120 | 15 | `/awarditem 130109` | `/action 1900000260` | `/action 1900000261` | 130100 |
| 131 | PhoenixArmor | 120 | 25 | `/awarditem 131109` | `/action 1900000262` | `/action 1900000263` | 131100 |
| 132 | Dress | 12 | 0 | `/awarditem 132019` | `/action 1900000264` | `/action 1900000265` | 132010 |
| 133 | PhoenixJerkin | 120 | 45 | `/awarditem 133109` | `/action 1900000266` | `/action 1900000267` | 133100 |
| 134 | PineRobe | 120 | 190 | `/awarditem 134109` | `/action 1900000268` | `/action 1900000269` | 134100 |
| 141 | PrismHeadband | 120 | 25 | `/awarditem 141109` | `/action 1900000282` | `/action 1900000283` | 141100 |
| 142 | PhoenixPlume | 120 | 45 | `/awarditem 142109` | `/action 1900000284` | `/action 1900000285` | 142100 |
| 150 | Thunder | 126 | 0 | `/awarditem 150249` | `/action 1900000300` | `/action 1900000301` | 150240 |
| 151 | Volcano | 127 | 0 | `/awarditem 151249` | `/action 1900000302` | `/action 1900000303` | 151240 |
| 152 | Lightning | 127 | 190 | `/awarditem 152259` | `/action 1900000304` | `/action 1900000305` | 152250 |
| 160 | Blizzard | 129 | 0 | `/awarditem 160249` | `/action 1900000320` | `/action 1900000321` | 160240 |
| 410 | BuriedBlade | 130 | 0 | `/awarditem 410339` | `/action 1900000820` | `/action 1900000821` | 444330 (shared weapon candidate) |
| 420 | KingOfSword | 130 | 0 | `/awarditem 420339` | `/action 1900000840` | `/action 1900000841` | 444330 (shared weapon candidate) |
| 421 | KingOfBacksword | 130 | 190 | `/awarditem 421339` | `/action 1900000842` | `/action 1900000843` | 421330 |
| 430 | MagicHook | 130 | 0 | `/awarditem 430339` | `/action 1900000860` | `/action 1900000861` | 444330 (shared weapon candidate) |
| 440 | LordWhip | 130 | 0 | `/awarditem 440339` | `/action 1900000880` | `/action 1900000881` | 444330 (shared weapon candidate) |
| 450 | MilitaryAxe | 130 | 0 | `/awarditem 450339` | `/action 1900000900` | `/action 1900000901` | 444330 (shared weapon candidate) |
| 460 | LightningHammer | 130 | 0 | `/awarditem 460339` | `/action 1900000920` | `/action 1900000921` | 444330 (shared weapon candidate) |
| 480 | KingsClub | 130 | 0 | `/awarditem 480339` | `/action 1900000960` | `/action 1900000961` | 444330 (shared weapon candidate) |
| 481 | FireScepter | 130 | 0 | `/awarditem 481339` | `/action 1900000962` | `/action 1900000963` | 444330 (shared weapon candidate) |
| 490 | BloodDagger | 130 | 0 | `/awarditem 490339` | `/action 1900000980` | `/action 1900000981` | 444330 (shared weapon candidate) |
| 500 | ShadowBow | 130 | 40 | `/awarditem 500329` | `/action 1900001000` | `/action 1900001001` | 500320 |
| 510 | DragonGlaive | 130 | 0 | `/awarditem 510339` | `/action 1900001020` | `/action 1900001021` | 555330 (shared weapon candidate) |
| 530 | ConquestPoleaxe | 130 | 0 | `/awarditem 530339` | `/action 1900001060` | `/action 1900001061` | 555330 (shared weapon candidate) |
| 540 | GodLongHammer | 130 | 0 | `/awarditem 540339` | `/action 1900001080` | `/action 1900001081` | 555330 (shared weapon candidate) |
| 560 | BattleSpear | 130 | 0 | `/awarditem 560339` | `/action 1900001120` | `/action 1900001121` | 555330 (shared weapon candidate) |
| 561 | ConquestWand | 130 | 0 | `/awarditem 561339` | `/action 1900001122` | `/action 1900001123` | 555330 (shared weapon candidate) |
| 580 | FastHalbert | 130 | 0 | `/awarditem 580339` | `/action 1900001160` | `/action 1900001161` | 555330 (shared weapon candidate) |
| 900 | DragonShield | 120 | 21 | `/awarditem 900109` | `/action 1900001800` | `/action 1900001801` | 900100 |

## Class loadouts

Each command grants one item into inventory. Keep enough free slots. Run a weapon command twice for a matching Trojan pair, or choose another one-handed weapon from the family table. Water and Fire share equipment here. These are maximum-level offensive examples, not defensive/PvP optimizations.

| Class | Slot | Item / level | Super base command | Fully upgraded command |
| --- | --- | --- | --- | --- |
| Trojan | Head | MagicCoronet / 120 | `/awarditem 118109` | `/action 1900000236` |
| Trojan | Armor | ConquestArmor / 120 | `/awarditem 130109` | `/action 1900000260` |
| Trojan | Right weapon | BuriedBlade / 130 | `/awarditem 410339` | `/action 1900000820` |
| Trojan | Left weapon | KingsClub / 130 | `/awarditem 480339` | `/action 1900000960` |
| Trojan | Necklace | Tornado / 130 | `/awarditem 120249` | `/action 1900000240` |
| Trojan | Ring | Thunder / 126 | `/awarditem 150249` | `/action 1900000300` |
| Trojan | Boots | Blizzard / 129 | `/awarditem 160249` | `/action 1900000320` |
| Warrior | Helmet | ConquestHelmet / 120 | `/awarditem 111109` | `/action 1900000222` |
| Warrior | Armor | PhoenixArmor / 120 | `/awarditem 131109` | `/action 1900000262` |
| Warrior | One-handed weapon | BuriedBlade / 130 | `/awarditem 410339` | `/action 1900000820` |
| Warrior | Shield | DragonShield / 120 | `/awarditem 900109` | `/action 1900001800` |
| Warrior | Necklace | Tornado / 130 | `/awarditem 120249` | `/action 1900000240` |
| Warrior | Ring | Thunder / 126 | `/awarditem 150249` | `/action 1900000300` |
| Warrior | Boots | Blizzard / 129 | `/awarditem 160249` | `/action 1900000320` |
| Archer | Hat | PhoenixHat / 120 | `/awarditem 113109` | `/action 1900000226` |
| Archer | Armor | PhoenixJerkin / 120 | `/awarditem 133109` | `/action 1900000266` |
| Archer | Bow | ShadowBow / 130 | `/awarditem 500329` | `/action 1900001000` |
| Archer | Necklace | Tornado / 130 | `/awarditem 120249` | `/action 1900000240` |
| Archer | Ring | Thunder / 126 | `/awarditem 150249` | `/action 1900000300` |
| Archer | Boots | Blizzard / 129 | `/awarditem 160249` | `/action 1900000320` |
| Water Taoist | Cap | UltimateCap / 120 | `/awarditem 114109` | `/action 1900000229` |
| Water Taoist | Robe | PineRobe / 120 | `/awarditem 134109` | `/action 1900000269` |
| Water Taoist | Backsword | KingOfBacksword / 130 | `/awarditem 421339` | `/action 1900000843` |
| Water Taoist | Bag | Sunshine / 126 | `/awarditem 121249` | `/action 1900000243` |
| Water Taoist | Bracelet | Lightning / 127 | `/awarditem 152259` | `/action 1900000305` |
| Water Taoist | Boots | Blizzard / 129 | `/awarditem 160249` | `/action 1900000321` |
| Fire Taoist | Cap | UltimateCap / 120 | `/awarditem 114109` | `/action 1900000229` |
| Fire Taoist | Robe | PineRobe / 120 | `/awarditem 134109` | `/action 1900000269` |
| Fire Taoist | Backsword | KingOfBacksword / 130 | `/awarditem 421339` | `/action 1900000843` |
| Fire Taoist | Bag | Sunshine / 126 | `/awarditem 121249` | `/action 1900000243` |
| Fire Taoist | Bracelet | Lightning / 127 | `/awarditem 152259` | `/action 1900000305` |
| Fire Taoist | Boots | Blizzard / 129 | `/awarditem 160249` | `/action 1900000321` |

Warrior can substitute a two-handed family such as 561 (wand), leaving the shield off. Archers also need arrows; arrows are consumables and are not assigned +12/sockets. Optional earrings, alternate headgear, heavy rings and other weapon families are listed above. Profession 15 = promoted Trojan, 25 = promoted Warrior, 45 = promoted Archer, 190 = native Taoist-family equipment mask; 0 has no profession requirement. Your current level-7 character cannot equip the level-120–130 set without progression changes; none were made by this work.
