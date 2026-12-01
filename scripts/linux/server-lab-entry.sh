#!/usr/bin/env bash
# Invoked only by the explicitly started lab container. All writable inputs are copies.
set -euo pipefail
[[ -f /lab/PREPARED.json ]] || { echo 'Prepare a new lab first.' >&2; exit 2; }
if [[ "${1:-observe}" = client && ! -f /lab/CLIENT-PREPARED.json ]]; then echo 'Prepare the client copy first.' >&2; exit 2; fi
if [[ "${1:-observe}" = interactive ]]; then
    [[ "${LAB_REDIRECT_IP:-}" = 10.50.65.1 && -x /lab/bin/client-tools ]] || { echo 'Expected explicit private interactive fixture.' >&2; exit 2; }
    [[ -z "$(ip -4 route show default)" ]] || { echo 'Interactive lab must have no default route.' >&2; exit 2; }
else
    [[ "$(ls /sys/class/net | tr '\n' ' ')" = 'lo ' ]] || { echo 'Lab requires --network none.' >&2; exit 2; }
fi
mkdir -p /lab/logs
logdir="$(mktemp -d /lab/logs/attempt-XXXXXXXX)"
exec > >(tee "$logdir/startup.log") 2>&1
echo "Evidence directory: $logdir"
wine --version > "$logdir/wine-version.txt"
dotnet --list-runtimes > "$logdir/dotnet-runtimes.txt"
cleanup() {
    wineserver -k || true
    if [[ -d /tmp/server/GameServer/syslog ]]; then cp -R /tmp/server/GameServer/syslog "$logdir/server-syslog" || true; fi
    jobs -pr | xargs -r kill 2>/dev/null || true
}
trap cleanup EXIT
# The legacy map loader makes many tiny reads. Keep execution on the container
# filesystem, with only immutable prepared inputs and evidence on the host mount.
cp -R /lab/server /tmp/server
Xvfb :99 -screen 0 1024x768x24 -nolisten tcp >"$logdir/xvfb.log" 2>&1 &
export DISPLAY=:99
wineboot -u >"$logdir/wineboot.log" 2>&1
wineserver -w
echo 'Starting bundled MySQL in recovery mode on container loopback only.'
wine /tmp/server/MYSQL/bin/mysqld-nt.exe --no-defaults --standalone --console \
    '--basedir=Z:\tmp\server\MYSQL' '--datadir=Z:\tmp\server\MYSQL\data' \
    --skip-innodb --skip-grant-tables --bind-address=127.0.0.1 --port=3306 \
    > "$logdir/mysql.log" 2>&1 &
mysql_ready=false
for ((attempt=0; attempt<30; attempt++)); do
    if wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root \
        --batch --skip-column-names --execute='SELECT VERSION()' >"$logdir/mysql-version.txt" 2>"$logdir/mysql-client.log"; then
        mysql_ready=true; break
    fi
    sleep 1
done
if ! "$mysql_ready"; then echo 'Bundled MySQL did not become ready; inspect logs/mysql.log.'; exit 1; fi
echo 'Bundled MySQL answered SELECT VERSION().'
mysql=(wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names)
source /opt/server-db-init.sh
initialize_sql_baseline /tmp/server
wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root \
    --batch --skip-column-names --execute='SHOW TABLES FROM cq' > "$logdir/database-tables.txt" 2>"$logdir/database-inspection.log"
wine /tmp/server/MYSQL/bin/mysqldump.exe --no-defaults --host=127.0.0.1 --user=root \
    --no-data cq > "$logdir/cq-schema.sql" 2>"$logdir/schema-dump.log"
wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root \
    --batch --skip-column-names \
    --execute='SELECT id,mapdoc,mapgroup,portal0_x,portal0_y,reborn_map FROM cq.cq_map ORDER BY id' \
    > "$logdir/server-maps.tsv" 2>"$logdir/map-inventory.log"
if [[ "${1:-observe}" = interactive ]]; then
    # A dedicated account fixture, not the bundled hardcoded/unchecked service.
    existing="$(wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names --execute="SELECT COUNT(*) FROM cq.account WHERE name='admin'" | tr -d '\r\n')"
    if [[ "$existing" = 0 ]]; then
        wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --execute="INSERT INTO cq.account (name,password) VALUES ('admin','admin')"
    elif [[ "$existing" = 1 ]]; then
        # Preserve the exact pre-existing requested row; this is only /tmp/server.
        wine /tmp/server/MYSQL/bin/mysqldump.exe --no-defaults --host=127.0.0.1 --user=root --no-create-info "--where=name='admin'" cq account > "$logdir/admin-account-before.sql"
        wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --execute="UPDATE cq.account SET password='admin' WHERE name='admin'"
    else
        echo 'Unexpected duplicate requested account; not modified.' >&2; exit 2
    fi
    wine /tmp/server/MYSQL/bin/mysql.exe --no-defaults --host=127.0.0.1 --user=root --batch --skip-column-names \
        --execute="SELECT id FROM cq.account WHERE name='admin' AND password='admin'" > "$logdir/admin-account-id.txt"
    account_id="$(tr -d '\r\n' < "$logdir/admin-account-id.txt")"
    [[ "$account_id" =~ ^[0-9]{1,10}$ ]] || { echo 'Requested account could not be verified.' >&2; exit 2; }
    account_id="$((10#$account_id))"
    [[ "$account_id" -gt 0 ]] || { echo 'Invalid account ID.' >&2; exit 2; }
    /lab/bin/client-tools lab-account "$LAB_REDIRECT_IP" "$account_id" > "$logdir/account.log" 2>&1 &
else
# The supplied managed replacement constructs a Windows-style configuration path.
# Preserve the assembly and provide an alias on Linux rather than patching its code.
mkdir -p /tmp/account /tmp/account-logs
cp -R /tmp/server/AccServer/. /tmp/account/
ln -s /tmp/account/config.json '/tmp/account\config.json'
(
    cd /tmp/account
    # Console.ReadKey requires a terminal; script supplies a private PTY.
    tail -f /dev/null | script -q -c 'dotnet TQAccServer.dll' /dev/null
) > "$logdir/account.log" 2>&1 &
fi
sleep 2
(
    cd /tmp/server/GameServer
    wine MsgServer.exe
) > "$logdir/msg.log" 2>&1 &
sleep 5
(
    cd /tmp/server/GameServer
    wine NpcServer.exe
) > "$logdir/npc.log" 2>&1 &
game_ready=false
for ((attempt=0; attempt<36; attempt++)); do
    if ss -ltn | grep -qE '127\.0\.0\.1:5816|0\.0\.0\.0:5816'; then game_ready=true; break; fi
    sleep 5
done
ss -ltnp > "$logdir/listeners.txt"
ps -eo pid,comm > "$logdir/processes.txt"
import -window root "$logdir/desktop.png" || true
printf '{"database_ready":true,"game_port_ready":%s,"live_session_verified":false}\n' "$game_ready" > "$logdir/status.json"
if [[ "${1:-observe}" = interactive ]]; then
    echo 'Interactive backend ready; wrapper publishes only host-loopback TCP 9958/5816. Client login verification pending.'
else
    echo 'Startup observation saved. No host ports are published and no client session was attempted.'
fi
if ! "$game_ready"; then echo 'Game port 5816 is not ready; inspect the saved desktop/logs.'; exit 1; fi
if [[ "${1:-observe}" = client ]]; then
    # This is already the explicitly prepared disposable client, never frozen assets.
    # Startup diagnostics do not need another full 1.3 GB copy across a Windows mount.
    (
        cd /lab/client
        LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe WINEDEBUG=+d3d,+wgl \
            wine explorer /desktop=OriginalClient,1024x768 Conquer.exe blacknull
    ) > "$logdir/original-client.log" 2>&1 &
    sleep 25
    import -window root "$logdir/original-client.png" || true
    ps -eo pid,comm > "$logdir/client-processes.txt"
    echo 'Original client launch attempted in the isolated desktop; inspect the image/log before claiming login.'
fi
if [[ "${1:-observe}" = hold || "${1:-observe}" = interactive ]]; then
    echo 'Holding isolated lab until stopped.'
    wait
fi
