# Native monster-name audit

## Missing creatures after a partial server restart

On December 1 the live database retained 477 types and 1,746 generators, with
zero orphaned generator/type links. Twin City retained 61 generators with a
combined maximum population of 2,772. However, NpcServer's old process had no
network connections; its log recorded closing its worker threads. MsgServer
had subsequently restarted while that inactive process remained. Ordinary
static NPC visibility did not establish creature-service health.

The repair restarted only the verified prepared NpcServer, leaving MsgServer,
MySQL, accounts and all monster/spawn SQL unchanged. Its connection was verified
at both TCP endpoints. Desktop startup now requires this connection and can
recover the inactive process. Cold startup waits for the game listener before
starting creatures. `control-private-vm.ps1 -Action NativeWorld` reports live
type/generator counts, orphan references and service connections; `-Page 1`
reads recent logs. This connection check does not alone prove every monster's
AI, spawn placement or rendered appearance.

The owner subsequently confirmed that both monsters and guards appeared again
in the original client. No monster-name rollback or spawn-table change was
needed for this recovery. The updated shortcut and bootstrap keep the service
connection check; a new complete cold-start session has not been repeated here.

## Name review

Reviewed all 477 native types against the repository-local 5721 English definitions and spawn rectangles. 299 have strong geographic matches; 297 are approved canonical records. The guarded patch renames 290 monster records and updates 33 exact name-bound action operands. Seven approved names were already correct.

Two matches (5055 and 5060, Wraith/WraithL124) remain unchanged because their shared old name is used by a quest operand that cannot safely choose between the two target names. The other 178 records lack sufficient matching source evidence; some are already readable. No 5721 stats, spawns, map populations, class data or SQL schema were imported.

Sources were copied into references/felixco/monster-reference-5721; IMPORT.json records file hashes. Matching uses map ID and exact/overlapping spawn rectangles, supported by type IDs, appearance, level and HP. A shared model/TypeID alone is insufficient. Later-patch map populations can differ: the 5721 1360-series includes starter monsters where the native 5065 source uses different quest creatures.

The full SQL baseline and round-trip verification are described in [server/README.md](../server/README.md). The versioned dictionary is [monster-names.json](../tools/localization/monster-names.json). Quest links, type IDs, stats and spawn regions are preserved. No English-dialog UI test was repeated.

Applied to the private native VM on 2026-11-30 after a fresh checkpoint and table
backups. Independent SQL read-back passed all 323 postconditions; both game/NPC
processes were running. Test[PM] retained level 130, 5,000,000 CPs, 30 free points
and eight inventory/equipment rows. The full English patch also regenerated
successfully from the original translation plan using this canonical dictionary.

| ID | Original label | Canonical candidate | Native maps | Decision |
| --- | --- | --- | --- | --- |
| 1 | 叫天鸡 | Pheasant | 1002 | Rename |
| 2 | 斑鸠王 | Turtledove | 1002 | Rename |
| 3 | 罗罗鸟 | Robin | 1002, 1523 | Rename |
| 4 | 幽冥鬼斧王 | Apparition | 1002 | Rename |
| 5 | 蹑空鬼斧王 | Poltergeist | 1002 | Rename |
| 6 | 翼蛇 | WingedSnake | 1011, 1076, 1523 | Rename |
| 7 | 土匪 | Bandit | 1011, 1076 | Rename |
| 8 | 火鼠 | Ratling | 1011, 1076 | Rename |
| 9 | 火精灵 | FireSpirit | 1011, 1076 | Rename |
| 10 | 须猕猴 | Macaque | 1020, 1075, 1523 | Rename |
| 11 | 巨臂猿 | GiantApe | 1020, 1075 | Rename |
| 12 | 天雷巨猿 | ThunderApe | 1020, 1075 | Rename |
| 13 | 蛇人 | Snakeman | 1020, 1075 | Rename |
| 14 | 沙怪 | SandMonster | 1000, 1077 | Rename |
| 15 | 锤山怪 | HillMonster | 1000, 1077 | Rename |
| 16 | 巨石怪 | RockMonster | 1000, 1077 | Rename |
| 17 | 鬼刃 | BladeGhost | 1000, 1061, 1077 | Rename |
| 18 | 金臂鸟人 | Birdman | 1015 | Rename |
| 19 | 银羽鹰王 | HawKing | 1013, 1015 | Rename |
| 20 | 土墓蝠 | TombBat | 1001, 1016 | Rename |
| 21 | 飞天鸡 | FlyingRooster | 1002 | Rename |
| 22 | 宝蓝鸠 | BlueCooer | 1002, 1523 | Rename |
| 23 | 卜卜鸟 | GameBird | 1002 | Rename |
| 24 | 蹑空鬼斧卫 | WarGhost | 1002 | Rename |
| 25 | 蹑空战鬼王 | BattleGhost | 1002 | Rename |
| 26 | 火蛇 | FireSnake | 1011 | Rename |
| 27 | 恶山贼 | CateranBoss | 1011 | Rename |
| 28 | 蓝灵 | BlueElf | 1011, 1523 | Rename |
| 29 | 蓝灵王 | ElfKing | 1011 | Rename |
| 30 | 灵猕猴 | SmartMonkey | 1020 | Rename |
| 31 | 巨吼猿 | RoaringApe | 1020 | Rename |
| 32 | 野莽雪猿 | SnowApe | 1000, 1020 | Rename |
| 33 | 狂蛇妖 | CrazySnake | 1000, 1020 | Rename |
| 34 | 沙魔 | SandDevil | 1000 | Rename |
| 35 | 敲山怪 | MountMonster | 1000 | Rename |
| 36 | 擂石怪 | StoneMonster | 1000 | Rename |
| 37 | 魔刃 | BladeMonster | 1000 | Rename |
| 38 | 金臂鸟王 | BirdKing | 1015 | Rename |
| 39 | 银羽魔鹰 | SilverHawk | 1015 | Rename |
| 40 | 大盗 | Robber | 1015 | Rename |
| 51 | 石怪 | RockMonster | 1021 | Rename |
| 55 | 湖岛强匪 | BanditL97 | 1014, 1015 | Rename |
| 56 | 嗜血蝙蝠 | BloodyBat | 1001 | Rename |
| 57 | 牛怪 | BullMonster | 1001 | Rename |
| 58 | 血影红魔 | RedDevilL117 | 1001 | Rename |
| 59 | 15级石怪 | RockMonsterL17 | 1003 | Rename |
| 64 | 破空鬼斧王 | HeavyGhostL23 | 1002 | Rename |
| 65 | 尖啸翼蛇 | WingedSnakeL28 | 1011 | Rename |
| 66 | 精悍土匪 | BanditL33 | 1011 | Rename |
| 67 | 尖牙火鼠 | FireRatL38 | 1011 | Rename |
| 68 | 怒火精灵 | FireSpiritL43 | 1011, 1523 | Rename |
| 69 | 成年猕猴 | MacaqueL48 | 1020 | Rename |
| 70 | 长臂猿 | GiantApeL53 | 1020 | Rename |
| 71 | 暴雷巨猿 | ThunderApeL58 | 1020 | Rename |
| 72 | 血怒蛇人 | SnakemanL63 | 1020 | Rename |
| 73 | 砾沙怪 | SandMonsterL68 | 1000 | Rename |
| 74 | 震山怪 | HillMonsterL73 | 1000 | Rename |
| 75 | 雷石怪 | RockMonsterL78 | 1000 | Rename |
| 76 | 狡诈鬼刃 | BladeGhostL83 | 1000 | Rename |
| 77 | 狂暴鸟人 | BirdmanL88 | 1015 | Rename |
| 78 | 银羽鹰魔 | HawkL93 | 1015, 1523 | Rename |
| 79 | 湖岛悍匪 | BanditL98 | 1015 | Rename |
| 80 | 巨型土墓蝠 | TombBatL103 | 1001 | Rename |
| 81 | 血翼蝙蝠 | BloodyBatL108 | 1001 | Rename |
| 82 | 蛮牛怪 | BullMonsterL113 | 1001 | Rename |
| 83 | 魅影红魔 | RedDevilL118 | 1001 | Rename |
| 84 | 匪兵 | Banditti | 1015 | Rename |
| 85 | 匪王 | SeniorBandit | 1015 | Rename |
| 86 | 吸血蝙蝠 | VampireBat | 1001 | Rename |
| 87 | 吸血蝠王 | VampireKing | 1001 | Rename |
| 88 | 血魔 | BloodyDevil | 1001 | Rename |
| 89 | 冷血魔头 | DevilKing | 1001 | Rename |
| 90 | 飞天蝠 | FlyingBat | 1015 | Rename |
| 91 | 嗜血蝠王 | BloodyKing | 1001 | Rename |
| 92 | 牛魔 | BullDevil | 1001 | Rename |
| 93 | 绿魔 | GreenDevil | 1001, 1523 | Rename |
| 100 | 骷髅小兵 | — |  | Retain: insufficient evidence |
| 101 | 幽灵战士 | — |  | Retain: insufficient evidence |
| 102 | 骷髅灵帝 | — |  | Retain: insufficient evidence |
| 103 | 幽灵战神 | — |  | Retain: insufficient evidence |
| 105 | 铁石怪 | RockMonsterL17 | 1028 | Rename |
| 106 | 铜石怪 | RockMonsterL42 | 1025 | Rename |
| 107 | 银石怪 | RockMonsterL72 | 1026 | Rename |
| 108 | 金石怪 | RockMonsterL92 | 1027 | Rename |
| 110 | 追风翼蛇 | — |  | Retain: insufficient evidence |
| 111 | 异域土匪 | — |  | Retain: insufficient evidence |
| 112 | 异火鼠 | — |  | Retain: insufficient evidence |
| 113 | 逆火精灵 | — |  | Retain: insufficient evidence |
| 120 | 小猕猴 | — |  | Retain: insufficient evidence |
| 121 | 巨灵猿 | — |  | Retain: insufficient evidence |
| 122 | 天吼巨猿 | — |  | Retain: insufficient evidence |
| 123 | 蛇怪 | — |  | Retain: insufficient evidence |
| 124 | 沙妖 | — |  | Retain: insufficient evidence |
| 125 | 投石怪 | LapidatingMob | 1077 | Rename |
| 126 | 揽山怪 | — |  | Retain: insufficient evidence |
| 127 | 妖刀 | — |  | Retain: insufficient evidence |
| 200 | 嗜血魔头 | DevilKingL120 | 1300 | Rename |
| 201 | 沥血魔头 | DevilKingL122 | 1300 | Rename |
| 900 | 治安卫兵 | Guard1 | 700, 1000, 1001, 1002, 1005, 1007, 1008, 1009, 1011, 1015, 1020, 1210, 1213, 1360, 1361, 1362, 1363, 1364, 1511 | Already canonical |
| 910 | 巡逻卫兵 | Guard2 | 1002, 1011 | Already canonical |
| 911 | 巡逻卫兵 | Guard2 | 1002 | Already canonical |
| 1400 | 大型翼蛇 | HugeSnake | 1215 | Rename |
| 1401 | 土匪头目 | BanditLeader | 1215 | Already canonical |
| 1402 | 大型火精灵 | HugeSpirit | 1215 | Rename |
| 1403 | 山贼喽啰 | CateranSoldier | 1207 | Rename |
| 1404 | 高级山贼 | SeniorCateran | 1207 | Rename |
| 1405 | 山贼头目 | CateranLeader | 1207 | Rename |
| 1406 | 高级山贼头目 | ChiefCateran | 1208 | Rename |
| 1407 | 巨猿 | HugeApe | 1214 | Rename |
| 1408 | 高级巨猿 | SeniorApe | 1214 | Rename |
| 1409 | 变异巨猿 | AlienApe | 1214 | Rename |
| 1410 | 高级蛇人 | SeniorSnakeman | 1214 | Rename |
| 1411 | 巨蛇人 | Serpent | 1217 | Rename |
| 1412 | 高级巨蛇人 | SeniorSerpent | 1217 | Rename |
| 1413 | 变异巨蛇人 | AlienSerpent | 1217 | Rename |
| 1414 | 巨蛇怪 | Basilisk | 1217 | Rename |
| 1610 | 小妖精 | — |  | Retain: insufficient evidence |
| 2000 | 鬼将 | — |  | Retain: insufficient evidence |
| 2001 | 鬼将 | — |  | Retain: insufficient evidence |
| 2002 | 鬼将 | — |  | Retain: insufficient evidence |
| 2003 | 鬼将 | — |  | Retain: insufficient evidence |
| 2005 | 水灵 | — |  | Retain: insufficient evidence |
| 2006 | 水灵 | — |  | Retain: insufficient evidence |
| 2007 | 水灵 | — |  | Retain: insufficient evidence |
| 2008 | 水灵 | — |  | Retain: insufficient evidence |
| 2009 | 水灵 | — |  | Retain: insufficient evidence |
| 2010 | 鬼将 | — |  | Retain: insufficient evidence |
| 2011 | 鬼将 | — |  | Retain: insufficient evidence |
| 2012 | 鬼将 | — |  | Retain: insufficient evidence |
| 2013 | 鬼将 | — |  | Retain: insufficient evidence |
| 2020 | 神甲 | — |  | Retain: insufficient evidence |
| 2021 | 神甲 | — |  | Retain: insufficient evidence |
| 2022 | 神甲 | — |  | Retain: insufficient evidence |
| 2023 | 神甲 | — |  | Retain: insufficient evidence |
| 2024 | 神甲 | — |  | Retain: insufficient evidence |
| 2030 | 夜叉 | — |  | Retain: insufficient evidence |
| 2031 | 夜叉 | — |  | Retain: insufficient evidence |
| 2032 | 夜叉 | — |  | Retain: insufficient evidence |
| 2033 | 夜叉 | — |  | Retain: insufficient evidence |
| 2034 | 夜叉 | — |  | Retain: insufficient evidence |
| 2040 | 水灵 | — |  | Retain: insufficient evidence |
| 2041 | 水灵 | — |  | Retain: insufficient evidence |
| 2042 | 水灵 | — |  | Retain: insufficient evidence |
| 2043 | 水灵 | — |  | Retain: insufficient evidence |
| 2090 | 地宫强盗 | — |  | Retain: insufficient evidence |
| 2091 | 地宫劫匪 | — |  | Retain: insufficient evidence |
| 2092 | 地宫盗贼 | — |  | Retain: insufficient evidence |
| 2093 | 银羽使者 | BirdmanRain | 1013, 1015 | Rename |
| 2094 | 变异巨蛇人使者 | RainSerpent | 1217 | Rename |
| 2095 | 巨蛇人使者 | — | 1217 | Retain: insufficient evidence |
| 2100 | 叫天鸡 | — |  | Retain: insufficient evidence |
| 2101 | 罗罗鸟 | — |  | Retain: insufficient evidence |
| 2102 | 幽冥鬼斧王 | — |  | Retain: insufficient evidence |
| 2130 | 双翼飞鼠 | — |  | Retain: insufficient evidence |
| 2131 | 蝙蝠 | — |  | Retain: insufficient evidence |
| 2132 | 黄鼠狼 | — |  | Retain: insufficient evidence |
| 3000 | 藏山怪 | OddMonster | 1040 | Rename |
| 3001 | 北山怪 | NorthMonster | 1040 | Rename |
| 3002 | 南山怪 | SouthMonster | 1040 | Rename |
| 3003 | 西山怪 | WestMonster | 1040 | Rename |
| 3004 | 东山怪 | EastMonster | 1040 | Rename |
| 3005 | 暴怒鬼刃 | FuryGhost | 1040 | Rename |
| 3006 | 狂啸鬼刃 | CrazyGhost | 1040 | Rename |
| 3007 | 嘶吼鬼刃 | RoaringGhost | 1040 | Rename |
| 3008 | 惊慑鬼刃 | ScaryGhost | 1040 | Rename |
| 3009 | 酣血鬼刃 | BloodGhost | 1040 | Rename |
| 3010 | 铁头鸟怪 | IronBird | 1040 | Rename |
| 3011 | 铜腹鸟怪 | CopperBird | 1040 | Rename |
| 3012 | 银臂鸟怪 | SilverBird | 1040 | Rename |
| 3013 | 金羽鸟怪 | GoldenBird | 1040 | Rename |
| 3014 | 冲霄鸟怪 | FastBird | 1040 | Rename |
| 3015 | 暴走土匪 | BrutalBandit | 1040 | Rename |
| 3016 | 暴走狂匪 | WildBandit | 1040 | Rename |
| 3017 | 独眼暴匪 | CruelBandit | 1040 | Rename |
| 3018 | 独眼悍匪 | SingleEye | 1040 | Rename |
| 3019 | 霸刀寇匪 | TyrantBandit | 1040 | Rename |
| 3020 | 变种血魔 | AberrantEvil | 1040 | Rename |
| 3021 | 蛇妖 | CecropsBoss | 1040 | Rename |
| 3022 | 顽固牛精 | Minotaur | 1040 | Rename |
| 3023 | 砍头鬼 | Jumpy | 1040 | Rename |
| 3024 | 劣猴精 | EvilMonkey | 1040 | Rename |
| 3025 | 兽人将 | — |  | Retain: insufficient evidence |
| 3026 | 九天魔鹰 | — |  | Retain: insufficient evidence |
| 3027 | 移山怪 | — |  | Retain: insufficient evidence |
| 3028 | 撼山怪 | — |  | Retain: insufficient evidence |
| 3029 | 铁臂鹰王 | — |  | Retain: insufficient evidence |
| 3031 | 山贼王 | Cateran | 1011 | Rename |
| 3032 | 毒火鼠 | PoisonousRat | 1011 | Rename |
| 3033 | 石匪 | StoneBandit | 1000 | Rename |
| 3035 | 幻境守卫 | — | 1730, 1731, 1732, 1733, 1734, 1735 | Retain: insufficient evidence |
| 3039 | 精灵 | — |  | Retain: insufficient evidence |
| 3050 | 异族蛇人 | HeresySnakeman | 1020 | Rename |
| 3100 | 火蛇精 | FireSnakeSpirit | 1063 | Rename |
| 3101 | 火蛇怪 | ToughSnake | 1063 | Rename |
| 3102 | 蛇王 | SnakeKing | 1063 | Rename |
| 3103 | 水蛇 | WaterSnake | 1063 | Rename |
| 3120 | 帮派神兽 | GuildBeast | 1038 | Already canonical |
| 3130 | 雪芝精 | GanodermaL72 | 1011 | Rename |
| 3131 | 血芝精 | GanodermaL70 | 1011 | Rename |
| 3132 | 琼芝精 | GanodermaL74 | 1011 | Rename |
| 3133 | 何芝精 | GanodermaL76 | 1011 | Rename |
| 3134 | 巨斧王 | TitanL77 | 1020 | Rename |
| 3135 | 巨斧君 | TitanL75 | 1020 | Rename |
| 3136 | 巨斧尊 | TitanL79 | 1020 | Rename |
| 3137 | 巨斧将 | TitanL81 | 1020 | Rename |
| 3138 | 流星宝箱 | — |  | Retain: insufficient evidence |
| 3141 | 晶奴 | Slinger | 1351 | Rename |
| 3142 | 臾鬼 | GoldGhost | 1351 | Rename |
| 3143 | 夷光 | Gibbon | 1351 | Rename |
| 3144 | 修罗斩 | Bladeling | 1352 | Rename |
| 3145 | 灵鼠 | AgileRat | 1352 | Rename |
| 3146 | 玄兜 | NagaLord | 1352 | Rename |
| 3147 | 火鹫 | BlueBird | 1353 | Rename |
| 3148 | 蝠獍 | FiendBat | 1353 | Rename |
| 3149 | 厉爪 | Talon | 1353 | Rename |
| 3155 | 牛精 | MinotaurL120 | 1354 | Rename |
| 3156 | 瑶姬 | Howler | 1354 | Rename |
| 3160 | 火轮夜叉 | — | 1360 | Retain: insufficient evidence |
| 3161 | 金眼水精 | — | 1360 | Retain: insufficient evidence |
| 3162 | 守护铜鹰 | — | 1360 | Retain: insufficient evidence |
| 3163 | 夜叉仆从 | — | 1360 | Retain: insufficient evidence |
| 3164 | 夜叉鬼仆 | — | 1360 | Retain: insufficient evidence |
| 3165 | 玉鳞水精 | — | 1360 | Retain: insufficient evidence |
| 3166 | 守护金鹰 | — | 1360 | Retain: insufficient evidence |
| 3167 | 碧涛狂龙 | — | 1360 | Retain: insufficient evidence |
| 3168 | 幽梦蛇 | — | 1361 | Retain: insufficient evidence |
| 3169 | 斩世兽魔 | — | 1361 | Retain: insufficient evidence |
| 3170 | 蓝影巨蛇 | — | 1361 | Retain: insufficient evidence |
| 3171 | 沼泽毒鼠 | — | 1361 | Retain: insufficient evidence |
| 3172 | 噬影兽魔 | — | 1361 | Retain: insufficient evidence |
| 3173 | 暗梦蛇 | — | 1361 | Retain: insufficient evidence |
| 3174 | 兽魔骸鬼 | — | 1361 | Retain: insufficient evidence |
| 3175 | 斑王腹鼠 | — | 1361 | Retain: insufficient evidence |
| 3176 | 烈血战猿 | — | 1362 | Retain: insufficient evidence |
| 3177 | 巨翼山魈 | — | 1362 | Retain: insufficient evidence |
| 3178 | 影妖武皇 | — | 1362 | Retain: insufficient evidence |
| 3179 | 罗刹匪卒 | — | 1362 | Retain: insufficient evidence |
| 3180 | 灵山猿猴 | — | 1362 | Retain: insufficient evidence |
| 3181 | 飞影罗刹 | — | 1362 | Retain: insufficient evidence |
| 3182 | 移山天猿 | — | 1362 | Retain: insufficient evidence |
| 3183 | 罗刹匪首 | — | 1362 | Retain: insufficient evidence |
| 3184 | 蛇妖战鬼 | — | 1363 | Retain: insufficient evidence |
| 3185 | 天罗暗牙兽 | — | 1363 | Retain: insufficient evidence |
| 3186 | 烈火居士 | — | 1363 | Retain: insufficient evidence |
| 3187 | 怒鳞蛇将 | — | 1363 | Retain: insufficient evidence |
| 3188 | 碧牙蛇妖 | — | 1363 | Retain: insufficient evidence |
| 3189 | 刀翼兽神 | — | 1363 | Retain: insufficient evidence |
| 3190 | 幽夜炎蝠兽 | — | 1363 | Retain: insufficient evidence |
| 3191 | 紫翼蝠王 | — | 1363 | Retain: insufficient evidence |
| 3192 | 赤甲蛮牛 | — | 1364 | Retain: insufficient evidence |
| 3193 | 流水荒神 | — | 1364 | Retain: insufficient evidence |
| 3194 | 重瞳炎帝 | — | 1364 | Retain: insufficient evidence |
| 3195 | 千年精石 | — | 1364 | Retain: insufficient evidence |
| 3196 | 落日蛮牛 | — | 1364 | Retain: insufficient evidence |
| 3197 | 熔火荒神 | — | 1364 | Retain: insufficient evidence |
| 3198 | 枫林仙主 | — | 1364 | Retain: insufficient evidence |
| 3199 | 黄金蛮牛王 | — | 1364 | Retain: insufficient evidence |
| 3320 | 功夫兔 | — |  | Retain: insufficient evidence |
| 3321 | 天晴猪 | — |  | Retain: insufficient evidence |
| 3322 | 司仪兔 | — |  | Retain: insufficient evidence |
| 3323 | 鹰王护法 | — |  | Retain: insufficient evidence |
| 3324 | 神鹰护法 | — |  | Retain: insufficient evidence |
| 3526 | 火灵蝠 | FireBat | 1000 | Rename |
| 3550 | 生命神猿 | LifeApe | 1550 | Rename |
| 3551 | 力量神猿 | StrengthApe | 1551 | Rename |
| 3552 | 灵巧神猿 | DexterityApe | 1552 | Rename |
| 3553 | 魔法神猿 | ManaApe | 1553 | Rename |
| 3560 | 石头怪 | — |  | Retain: insufficient evidence |
| 3561 | 火鸡怪 | — |  | Retain: insufficient evidence |
| 3562 | 800磅肥火鸡 | — |  | Retain: insufficient evidence |
| 3563 | 小火蛇 | — |  | Retain: insufficient evidence |
| 3564 | 沙子怪 | — |  | Retain: insufficient evidence |
| 3579 | 鱼女 | — |  | Retain: insufficient evidence |
| 3580 | 扇姬 | — |  | Retain: insufficient evidence |
| 3582 | 丛林鸡 | — |  | Retain: insufficient evidence |
| 3583 | 焰熔鸡 | — |  | Retain: insufficient evidence |
| 3584 | 妖姬 | — |  | Retain: insufficient evidence |
| 3585 | 叫花鸡 | — |  | Retain: insufficient evidence |
| 3586 | 蛟女 | — |  | Retain: insufficient evidence |
| 3600 | 溪谷邪鬼 | ValeDemon | 1700 | Rename |
| 3601 | 泥潭邪鬼 | MudDemon | 1700 | Rename |
| 3602 | 深渊邪鬼 | AbyssDemon | 1700 | Rename |
| 3603 | 邪鬼王 | DemonLord | 1700 | Rename |
| 3604 | 鸣蛇 | SingingSerpent | 1700 | Rename |
| 3605 | 吼蛇 | RoaringSerpent | 1700 | Rename |
| 3606 | 泣蛇 | CryingSerpent | 1700 | Rename |
| 3607 | 千年蛇精 | SerpentSpirit | 1700 | Rename |
| 3608 | 青角 | BlueFiend | 1700 | Rename |
| 3609 | 赤角 | RedFiend | 1700 | Rename |
| 3610 | 玄角 | WhiteFiend | 1700 | Rename |
| 3611 | 角鬼将 | FiendLord | 1700 | Rename |
| 3612 | 风猿 | WindApe | 1700 | Already canonical |
| 3613 | 雨猿 | RainApe | 1700 | Already canonical |
| 3614 | 雷猿 | LightningApe | 1700 | Rename |
| 3615 | 暴怒神猿 | FuryApe | 1700 | Rename |
| 3616 | 木灵冥车 | WoodHades | 1700 | Rename |
| 3617 | 水灵冥车 | WaterHades | 1700 | Rename |
| 3618 | 土灵冥车 | EarthHades | 1700 | Rename |
| 3619 | 冥车首领 | HadesLord | 1700 | Rename |
| 3620 | 赤焰 | FuryBat | 1700 | Rename |
| 3621 | 嗜血 | CruelBat | 1700 | Rename |
| 3622 | 食仙 | ViciousBat | 1700 | Rename |
| 3623 | 空灵魔 | DemonBat | 1700 | Rename |
| 3624 | 嚼骨骷髅 | BoneSkeleton | 1700 | Rename |
| 3625 | 残肢骷髅 | LameSkeleton | 1700 | Rename |
| 3626 | 腐肉骷髅 | CarrionSkeleton | 1700 | Rename |
| 3627 | 积怨恶魂 | FurySkeleton | 1700 | Rename |
| 3628 | 嗔兽 | AngryBeast | 1700 | Rename |
| 3629 | 疑兽 | SensitiveBeast | 1700 | Rename |
| 3630 | 痴兽 | CrazyBeast | 1700 | Rename |
| 3631 | 无妄兽 | FearlessBeast | 1700 | Rename |
| 3632 | 山童 | HillSpirit | 1700 | Rename |
| 3633 | 飞缘魔 | SwiftDevil | 1700 | Rename |
| 3634 | 焚书妖妃 | Banshee | 1700 | Rename |
| 3635 | 净珏魔 | CleansingDevil | 1700 | Rename |
| 3636 | 嘲风 | — | 1700 | Retain: insufficient evidence |
| 3637 | 蒲牢 | — | 1700 | Retain: insufficient evidence |
| 3638 | 离吻 | — | 1700 | Retain: insufficient evidence |
| 3639 | 震宇 | — | 1700 | Retain: insufficient evidence |
| 3640 | 闻天 | — | 1700 | Retain: insufficient evidence |
| 3641 | 帝乙 | — | 1700 | Retain: insufficient evidence |
| 3642 | 盘庚 | — | 1700 | Retain: insufficient evidence |
| 3643 | 诸亥 | — | 1700 | Retain: insufficient evidence |
| 3644 | 蚩尤 | — | 1700 | Retain: insufficient evidence |
| 3645 | 兽形蚩尤 | — | 1700 | Retain: insufficient evidence |
| 3646 | 狂躁蚩尤 | FurySatan | 1700 | Rename |
| 3706 | 彩蛋鸡2号 | — |  | Retain: insufficient evidence |
| 3707 | 彩蛋鸡8号 | — |  | Retain: insufficient evidence |
| 3708 | 彩蛋鸡13号 | — |  | Retain: insufficient evidence |
| 3709 | 彩蛋鸡23号 | — |  | Retain: insufficient evidence |
| 4020 | 戾兽鬼 | — |  | Retain: insufficient evidence |
| 4021 | 血狱冥王 | — |  | Retain: insufficient evidence |
| 4022 | 炼狱冥王 | — |  | Retain: insufficient evidence |
| 4023 | 水狱冥王 | — |  | Retain: insufficient evidence |
| 4024 | 炎狱冥王 | — |  | Retain: insufficient evidence |
| 4025 | 风狱冥王 | — |  | Retain: insufficient evidence |
| 4026 | 岩狱冥王 | — |  | Retain: insufficient evidence |
| 4027 | 幻狱冥王 | — |  | Retain: insufficient evidence |
| 4028 | 北冥天王 | — |  | Retain: insufficient evidence |
| 4030 | 六天冥王 | — |  | Retain: insufficient evidence |
| 4031 | 积怨恶魂 | — |  | Retain: insufficient evidence |
| 4032 | 蓝灵王1 | — |  | Retain: insufficient evidence |
| 4033 | 血翼蝙蝠 | — |  | Retain: insufficient evidence |
| 4034 | 锤山王 | — |  | Retain: insufficient evidence |
| 4035 | 金臂鸟王 | — |  | Retain: insufficient evidence |
| 4036 | 翼蛇王 | — |  | Retain: insufficient evidence |
| 4050 | 横山夕 | — |  | Retain: insufficient evidence |
| 4051 | 擂山夕 | — |  | Retain: insufficient evidence |
| 4052 | 破山夕 | — |  | Retain: insufficient evidence |
| 4058 | 比特猪 | — |  | Retain: insufficient evidence |
| 4060 | 比特猪 | — |  | Retain: insufficient evidence |
| 5045 | 邪鬼卒 | UndeadSoldier | 4021 | Rename |
| 5046 | 冥鬼卒 | Phantom | 4021 | Rename |
| 5049 | 邪鬼枪卒 | UndeadSpearman | 4021 | Rename |
| 5050 | 冥鬼枪卒 | Revenant | 4021 | Rename |
| 5051 | 冥卒统领 | Eidolon | 4021 | Rename |
| 5053 | 恶鬼妇 | Temptress | 4022 | Rename |
| 5054 | 幽冥犬 | Centicore | 4022 | Rename |
| 5055 | 九冥护法 | Wraith | 4023 | Retain: quest-name ambiguity |
| 5056 | 巨冥魔 | HellTroll | 4022 | Rename |
| 5057 | 冥蛇卫 | Naga | 4022 | Rename |
| 5058 | 护阵妖姬 | Syren | 4025 | Rename |
| 5059 | 六天冥王 | — |  | Retain: insufficient evidence |
| 5060 | 九冥护法 | WraithL124 | 4024 | Retain: quest-name ambiguity |
| 6000 | 蛮角 | ToughHorn | 1043 | Rename |
| 6001 | 蛮角 | ToughHorn | 1044 | Rename |
| 6002 | 蛮角 | ToughHorn | 1045 | Rename |
| 6003 | 蛮角 | ToughHorn | 1046 | Rename |
| 6004 | 蛮角 | ToughHorn | 1047 | Rename |
| 6005 | 蛮角 | ToughHorn | 1048 | Rename |
| 6006 | 蛮角 | ToughHorn | 1049 | Rename |
| 6010 | 独霸天 | LonelyTyrant | 1011 | Rename |
| 6011 | 鬼王 | Ghost | 1000 | Rename |
| 6015 | 猴精 | MonkeyMonster | 1070 | Rename |
| 6016 | 怒蛇妖 | Cecrops | 1070 | Rename |
| 6017 | 猿怪 | ApeMonster | 1070 | Rename |
| 6018 | 巨蟒蛇精 | Python | 1070 | Already canonical |
| 7000 | 神魔护卫 | DevilGuard | 1052 | Rename |
| 7001 | 试炼战魔 | WarriorDevil | 1052 | Rename |
| 7002 | 试炼武魔 | TrojanDevil | 1052 | Rename |
| 7003 | 试炼弓魔 | ArcherDevil | 1052 | Rename |
| 7004 | 试炼火魔 | FireDevil | 1052 | Rename |
| 7005 | 试炼水魔 | WaterDevil | 1052 | Rename |
| 7006 | 虚空灵兽 | GuildBeast | 1038 | Rename |
| 8100 | 帝君使者 | HumanMessenger | 1002 | Rename |
| 8101 | 翼蛇王使者 | WingedSnakeMsgr | 1011 | Rename |
| 8102 | 匪王使者 | BanditMessenger | 1011 | Rename |
| 8103 | 鼠王使者 | RatMessenger | 1011 | Rename |
| 8104 | 精灵王使者 | ElfMessenger | 1011 | Rename |
| 8105 | 猴王使者 | MonkeyMessenger | 1020 | Rename |
| 8106 | 巨臂猿君使者 | GiantApeMsgr | 1020 | Rename |
| 8107 | 天雷猿君使者 | ThunderApeMsgr | 1020 | Rename |
| 8108 | 蛇人王使者 | SnakemanMsgr | 1020 | Rename |
| 8109 | 沙怪王使者 | SandMonsterMsgr | 1000 | Rename |
| 8110 | 锤山王使者 | HillMonsterMsgr | 1000 | Rename |
| 8111 | 巨石王使者 | RockMonsterMsgr | 1000 | Rename |
| 8112 | 鬼刃王使者 | BladeGhostMsgr | 1000 | Rename |
| 8113 | 鸟人王使者 | BirdmanMsgr | 1015 | Rename |
| 8114 | 鹰王使者 | HawkMessenger | 1015 | Rename |
| 8115 | 匪君使者 | RobberMessenger | 1015 | Rename |
| 8116 | 蝠王使者 | BatMessenger | 1001 | Rename |
| 8117 | 血翼蝠王使者 | BloodyBatMsgr | 1001 | Rename |
| 8118 | 牛王使者 | BullMessenger | 1001 | Rename |
| 8119 | 魔君使者 | DevilMessenger | 1001 | Rename |
| 8200 | 帝君侍卫 | HumanAide | 1002 | Rename |
| 8201 | 翼蛇王侍卫 | WingedSnakeAide | 1011 | Rename |
| 8202 | 匪王侍卫 | BanditAide | 1011 | Rename |
| 8203 | 鼠王侍卫 | RatAide | 1011 | Rename |
| 8204 | 精灵王侍卫 | ElfAide | 1011 | Rename |
| 8205 | 猴王侍卫 | MonkeyAide | 1020 | Rename |
| 8206 | 巨臂猿君侍卫 | GiantApeAide | 1020 | Rename |
| 8207 | 天雷猿君侍卫 | ThunderApeAide | 1020 | Rename |
| 8208 | 蛇人王侍卫 | SnakemanAide | 1020 | Rename |
| 8209 | 沙怪王侍卫 | SandMonsterAide | 1000 | Rename |
| 8210 | 锤山王侍卫 | HillMonsterAide | 1000 | Rename |
| 8211 | 巨石王侍卫 | RockMonsterAide | 1000 | Rename |
| 8212 | 鬼刃王侍卫 | BladeGhostAide | 1000 | Rename |
| 8213 | 鸟人王侍卫 | BirdmanAide | 1015 | Rename |
| 8214 | 鹰王侍卫 | HawkAide | 1015 | Rename |
| 8215 | 匪君侍卫 | RobberAide | 1015 | Rename |
| 8216 | 蝠王侍卫 | BatAide | 1001 | Rename |
| 8217 | 血翼蝠王侍卫 | BloodyBatAide | 1001 | Rename |
| 8218 | 牛王侍卫 | BullAide | 1001 | Rename |
| 8219 | 魔君侍卫 | DevilAide | 1001 | Rename |
| 8300 | 鬼斧帝君 | GhostKing | 1002 | Rename |
| 8301 | 翼蛇王 | WingedSnakeKing | 1011 | Rename |
| 8302 | 匪王 | BanditKing | 1011 | Rename |
| 8303 | 鼠王 | RatKing | 1011 | Already canonical |
| 8304 | 精灵王 | ElfBoss | 1011 | Rename |
| 8305 | 猴王 | MonkeyKing | 1020 | Rename |
| 8306 | 巨臂猿君 | GiantApeKing | 1020 | Rename |
| 8307 | 天雷猿君 | ThunderApeKing | 1020 | Rename |
| 8308 | 蛇人王 | SnakemanKing | 1020 | Rename |
| 8309 | 沙怪王 | SandMonsterKing | 1000 | Rename |
| 8310 | 锤山王 | HillMonsterKing | 1000 | Rename |
| 8311 | 巨石王 | RockMonsterKing | 1000 | Rename |
| 8312 | 鬼刃王 | BladeGhostKing | 1000 | Rename |
| 8313 | 鸟人王 | BirdmanKing | 1015 | Rename |
| 8314 | 鹰王 | HawkBoss | 1015 | Rename |
| 8315 | 匪君 | RobberKing | 1015 | Rename |
| 8316 | 蝠王 | BatKing | 1001 | Rename |
| 8317 | 血翼蝠王 | BloodyKing | 1001 | Rename |
| 8318 | 牛王 | BullKing | 1001 | Rename |
| 8319 | 魔君 | EvilLord | 1001 | Rename |
| 8415 | 嗜宝鸡 | MeteorDove | 1210 | Rename |
| 8416 | 嗜宝鸡 | MeteorDove | 1210 | Rename |
| 8417 | 恶鬼 | EvilGhost | 1211 | Already canonical |
| 8418 | 夜叉 | NightDevil | 1211 | Rename |
| 8419 | 水魔兽 | WaterDevil | 1212 | Rename |
| 8420 | 水魔兽 | WaterDevil | 1212 | Rename |
| 8421 | 水魔兽 | WaterDevil | 1212 | Rename |
| 8422 | 水魔兽 | WaterDevil | 1219 | Rename |
| 8500 | 水魔尊 | WaterLord | 1212 | Rename |
| 9000 | 铁护卫 | — |  | Retain: insufficient evidence |
| 9001 | 铜护卫 | — |  | Retain: insufficient evidence |
| 9002 | 银护卫 | — |  | Retain: insufficient evidence |
| 9003 | 金护卫 | — |  | Retain: insufficient evidence |
| 9005 | 移魂蝙蝠 | — |  | Retain: insufficient evidence |
| 9006 | 挪魂蝙蝠 | — |  | Retain: insufficient evidence |
| 9007 | 移魄蝙蝠 | — |  | Retain: insufficient evidence |
| 9008 | 挪魄蝙蝠 | — |  | Retain: insufficient evidence |
| 9010 | 移魂蝠王 | — |  | Retain: insufficient evidence |
| 9011 | 挪魂蝠王 | — |  | Retain: insufficient evidence |
| 9012 | 移魄蝠王 | — |  | Retain: insufficient evidence |
| 9013 | 挪魄蝠王 | — |  | Retain: insufficient evidence |
| 9015 | 吸血蝠妖 | — |  | Retain: insufficient evidence |
| 9016 | 吸血蝠魔 | — |  | Retain: insufficient evidence |
| 9017 | 嗜血蝠妖 | — |  | Retain: insufficient evidence |
| 9018 | 嗜血蝠魔 | — |  | Retain: insufficient evidence |
| 9020 | 火精 | — |  | Retain: insufficient evidence |
| 9021 | 火灵 | — |  | Retain: insufficient evidence |
| 9022 | 火魔 | — |  | Retain: insufficient evidence |
| 9023 | 火神 | — |  | Retain: insufficient evidence |
| 9025 | 骷髅士兵 | — |  | Retain: insufficient evidence |
| 9026 | 骷髅战士 | — |  | Retain: insufficient evidence |
| 9027 | 骷髅将军 | — |  | Retain: insufficient evidence |
| 9028 | 骷髅王 | — |  | Retain: insufficient evidence |
