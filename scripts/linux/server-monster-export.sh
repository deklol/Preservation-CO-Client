#!/usr/bin/env bash
set -euo pipefail
source /scripts/server-text-export.sh
"${mysql[@]}" --execute='SELECT id,HEX(name),lookface,level,life,attack_min,attack_max,defence FROM cq.cq_monstertype ORDER BY id' >/evidence/monster-details.tsv
"${mysql[@]}" --execute='SELECT id,mapid,bound_x,bound_y,bound_cx,bound_cy,npctype,maxnpc FROM cq.cq_generator ORDER BY id' >/evidence/generators.tsv
"${mysql[@]}" --execute='SELECT id,HEX(name),mapdoc FROM cq.cq_map ORDER BY id' >/evidence/maps.tsv
