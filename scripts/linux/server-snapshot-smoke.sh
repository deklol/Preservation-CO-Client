#!/usr/bin/env bash
# Restore and validate only the disposable /tmp MySQL copy, never a live service.
set -euo pipefail
export SKIP_SOURCE_PATCH=1
source /scripts/server-text-export.sh
[[ -f /snapshot/cq.sql && -f /snapshot/counts.tsv ]] || exit 2
"${mysql[@]}" --execute='DROP DATABASE cq; CREATE DATABASE cq'
"${mysql[@]}" cq </snapshot/cq.sql >/evidence/restore.log
fingerprint() {
 local output="$1" table columns query
 : >"$output"
 while IFS= read -r table; do
  table="${table%$'\r'}"
  [[ "$table" =~ ^[a-zA-Z0-9_]+$ ]] || exit 2
  columns=$("${mysql[@]}" --execute="SHOW COLUMNS FROM cq.$table" | cut -f1 | tr -d '\r')
  query=$(printf '%s\n' "$columns" | awk 'BEGIN {printf "SELECT "} {if(NR>1)printf ",";printf "HEX(`%s`)",$0} END {printf " FROM cq.%s ORDER BY ","'"$table"'"}')
  query+=$(printf '%s\n' "$columns" | awk '{if(NR>1)printf ",";printf "`%s`",$0}')
  "${mysql[@]}" --execute="$query" > /tmp/table-rows.tsv
  "${mysql[@]}" --execute="SHOW CREATE TABLE cq.$table" >/tmp/table-schema.tsv
  printf '%s\t%s\t%s\t%s\n' "$table" "$(wc -l </tmp/table-rows.tsv)" "$(sha256sum /tmp/table-rows.tsv | cut -d' ' -f1)" "$(sha256sum /tmp/table-schema.tsv | cut -d' ' -f1)" >>"$output"
 done < <("${mysql[@]}" --execute='SHOW TABLES FROM cq')
}
fingerprint /evidence/before.tsv
if [[ -f /patch/manifest.json ]]; then
 cp /patch/manifest.json /evidence/applied-patch.json
 if [[ -d /patch/assets ]]; then cp -R /patch/assets /evidence/assets; fi
 expected=$(($(wc -l </patch/preconditions.sql)-1))
 "${mysql[@]}" cq </patch/preconditions.sql >/evidence/preconditions.txt
 [[ $(wc -l </evidence/preconditions.txt) -eq "$expected" ]]
 awk '{sub(/\r$/, "");if($0!="1")exit 1}' /evidence/preconditions.txt
 "${mysql[@]}" cq </patch/patch.sql >/evidence/apply.log
 "${mysql[@]}" cq </patch/postconditions.sql >/evidence/postconditions.txt
 [[ $(wc -l </evidence/postconditions.txt) -eq "$expected" ]]
 awk '{sub(/\r$/, "");if($0!="1")exit 1}' /evidence/postconditions.txt
fi
fingerprint /evidence/after.tsv
wine /tmp/mysql/bin/mysqldump.exe --no-defaults --host=127.0.0.1 --user=root --opt --quote-names cq >/evidence/cq.sql
"${mysql[@]}" --execute='SELECT id,level,profession,metempsychosis,strength,Speed,health,soul,additional_point,emoney,chk_sum FROM cq.cq_user WHERE account_id=3' >/evidence/admin-fixture.tsv
"${mysql[@]}" --execute='SELECT id,type,owner_id,player_id,position,gem1,gem2,magic3,reduce_dmg,add_life FROM cq.cq_item WHERE player_id=4983955 ORDER BY id' >/evidence/admin-inventory.tsv
echo 'SQL snapshot restored; full table fingerprints and requested patch checks completed.'
