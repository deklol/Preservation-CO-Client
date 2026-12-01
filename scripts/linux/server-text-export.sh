#!/usr/bin/env bash
# Explicit read-only source inspection. Only a disposable MySQL copy is started.
set -euo pipefail
[[ -f /lab/PREPARED.json && -d /lab/server/MYSQL && -d /evidence ]] || exit 2
[[ "$(ls /sys/class/net | tr '\n' ' ')" = 'lo ' ]] || exit 2
cp -R /lab/server/MYSQL /tmp/mysql
cleanup() { wineserver -k >/dev/null 2>&1 || true; }
trap cleanup EXIT
Xvfb :99 -screen 0 640x480x24 -nolisten tcp >/evidence/xvfb.log 2>&1 &
export DISPLAY=:99
wineboot -u >/evidence/wineboot.log 2>&1
wineserver -w
wine /tmp/mysql/bin/mysqld-nt.exe --no-defaults --standalone --console '--basedir=Z:\tmp\mysql' '--datadir=Z:\tmp\mysql\data' --skip-innodb --skip-grant-tables --bind-address=127.0.0.1 --port=3306 >/evidence/mysql.log 2>&1 &
mysql=(wine /tmp/mysql/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names)
ready=false
for ((attempt=0;attempt<30;attempt++)); do
 if "${mysql[@]}" --execute='SELECT VERSION()' >/evidence/version.txt 2>/evidence/mysql-client.log; then ready=true; break; fi
 sleep 1
done
"$ready" || exit 1
source /scripts/server-db-init.sh
initialize_sql_baseline /lab/server /tmp/mysql/data
"${mysql[@]}" --execute='SELECT id,HEX(name),lookface FROM cq.cq_monstertype ORDER BY id' >/evidence/monsters.tsv
"${mysql[@]}" --execute='SELECT id,HEX(name),lookface,type FROM cq.cq_npc ORDER BY id' >/evidence/npcs.tsv
"${mysql[@]}" --execute='SELECT id,id_next,id_nextfail,type,data,HEX(param) FROM cq.cq_action ORDER BY id' >/evidence/actions.tsv
"${mysql[@]}" --execute='SELECT id,HEX(name),lookface FROM cq.cq_dynanpc ORDER BY id' >/evidence/dynamic-npcs.tsv
cp /lab/server/GameServer/ini/Cn_Res.ini /evidence/Cn_Res.ini
cp /lab/server/GameServer/ini/StrRes.ini /evidence/StrRes.ini
if [[ -f /patch/manifest.json && ${SKIP_SOURCE_PATCH:-0} != 1 ]]; then
 "${mysql[@]}" cq </patch/preconditions.sql >/evidence/preconditions.txt
 expected=$(($(wc -l </patch/preconditions.sql)-1))
 [[ $(wc -l </evidence/preconditions.txt) -eq $expected ]]
 awk '{sub(/\r$/, ""); if ($0 != "1") exit 1}' /evidence/preconditions.txt
 "${mysql[@]}" cq </patch/patch.sql >/evidence/apply.txt
 "${mysql[@]}" cq </patch/postconditions.sql >/evidence/postconditions.txt
 [[ $(wc -l </evidence/postconditions.txt) -eq $expected ]]
 awk '{sub(/\r$/, ""); if ($0 != "1") exit 1}' /evidence/postconditions.txt
 echo "English SQL smoke passed: $expected exact checks before and after."
fi
echo 'Exported exact text bytes as hex; no live guest data or imported originals modified.'
