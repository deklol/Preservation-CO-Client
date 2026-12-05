#!/usr/bin/env bash
# Read static catalogs using the same isolated disposable native-MySQL harness.
set -euo pipefail
source /scripts/server-text-export.sh
"${mysql[@]}" --execute='SELECT id,HEX(name),req_profession,req_weaponskill,req_level,req_sex,req_force,req_speed,req_health,req_soul,attack_max,attack_min,defense,magic_atk,magic_def,amount_limit,gem1,gem2,magic3 FROM cq.cq_itemtype ORDER BY id' >/evidence/items.tsv
"${mysql[@]}" --execute='SELECT type,level,HEX(name),need_prof,need_level,auto_learn,learn_level,sort,weapon_subtype FROM cq.cq_magictype ORDER BY type,level,id' >/evidence/magic.tsv
"${mysql[@]}" --execute='SELECT typeid,level,life,attack_max,attack_min,defense,magic_atk,magic_def,dexterity,dodge FROM cq.cq_itemaddition ORDER BY typeid,level' >/evidence/item-additions.tsv
cp /lab/server/GameServer/ini/WeaponSkillLevelExp.ini /evidence/WeaponSkillLevelExp.ini
echo 'Exported original static item/magic/addition catalogs. No live database modified.'
