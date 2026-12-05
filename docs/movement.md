# Movement and sound

Online now supports local player walking/running and jumping through the native
game connection. The network worker owns real-time step scheduling; redraws only
sample its presentation. Left-click selects a path, holding/moving changes the
goal, `/` switches walk/run, Ctrl+left-click queues a jump and Space stops future
steps. The current step finishes because its packet is already sent. Focus loss
and exit dialogs also cancel planned movement. Shift turn-in-place remains
offline-only. See [online scope and verification](online-client.md).

Online paths use the existing collision planner and authored foot durations,
with a 256-cell bound. Jump validation/arc uses the existing limits below. Server
correction 108 snaps to the supplied coordinates, clears the old plan/progress,
invalidates stale input and sends acknowledgement 138. Own jump echoes confirm
the sent jump rather than playing it twice. Same-map relocations are applied;
different-map transfer remains an explicit disconnect/reconnect limitation.
There is no silent fallback to offline movement after an error. Native position
round trips are verified; native speed calibration and interactive comparisons
remain separate. NPC interaction, combat, portals and other moving actors are
still pending.

In the world, scroll up to magnify the scene around the character and scroll
down to return to the original 100% view. Each wheel notch adds 10 percentage
points, up to 250%; fractional touchpad input is supported. Zoom never goes
below 100%. The title displays the current percentage. The HUD, minimap, cursor
and dialogs keep their normal sizes. Walk/run and jump targets use the inverse
zoom transform; simulation speed and animation timing are unchanged. Wheel
zoom is inactive on frontend pages, while unfocused or while a modal is open.

The skeleton uses the main client's left/right step actions: walk 110/111,
run 120/121 and jump 130. Each accepted tile step alternates feet. Motion
selection and Action.dat timing use the same paired-action fallback as the
main client. Movement progress drives each step or jump pose.

Each walking/running step now uses that foot action's authored clip duration.
Fixed simulation steps and interpolated rendering keep movement, held input
and action events independent of redraw frequency. Ctrl+F6 selects a rendering cap
for comparison. See [the timing audit](movement-timing.md) for the evidence,
frame-stall/focus policy and remaining original-client calibration work.

ActionSound.ini selects sounds using the body, weapon family and action.
The equipped weapon tuple takes precedence over the authored 999 tuple.
Missing entries stay silent. Audio is decoded once through Rodio, the same
backend as the main client. Local sounds are centered, at the default 80%
effects volume. Missing files or an unavailable device do not stop the game.

The local foundation was taken from the main client's movement, appearance,
action-sound catalog and native audio code. The shared Rust networking worker
now supplies online movement timing/state without changing that offline path.
No sound files are included in this repository.
