#!/usr/bin/env bash
# Sourced after a loopback-only native MySQL client array has become ready.
initialize_sql_baseline() {
 local server_root="$1" data_root="${2:-$1/MYSQL/data}" sql expected actual existing marker
 sql="$server_root/baseline/cq.sql"
 [[ -f "$sql" ]] || return 0
 read -r expected <"$server_root/baseline/cq.sql.sha256"
 [[ "$expected" =~ ^[a-f0-9]{64}$ ]] || return 2
 actual=$(sha256sum "$sql" | cut -d' ' -f1)
 [[ "$actual" = "$expected" ]] || { echo 'SQL baseline digest mismatch.' >&2; return 2; }
 marker="$data_root/baseline-applied.sha256"
 existing=$("${mysql[@]}" --execute="SHOW DATABASES LIKE 'cq'" | tr -d '\r\n')
 if [[ -n "$existing" ]]; then
  [[ -f "$marker" && $(cat "$marker") = "$expected" ]] || { echo 'Existing CQ data has no matching import receipt; refusing to overwrite it.' >&2; return 2; }
  return 0
 fi
 [[ ! -e "$marker" ]] || { echo 'Import receipt exists but CQ is missing.' >&2; return 2; }
 "${mysql[@]}" --execute='CREATE DATABASE cq'
 "${mysql[@]}" cq <"$sql"
 printf '%s\n' "$expected" >"$marker"
 echo 'Imported the verified SQL baseline into a fresh CQ database.'
}
