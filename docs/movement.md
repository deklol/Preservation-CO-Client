# Movement and sound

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
and action events independent of redraw frequency. F6 selects a rendering cap
for comparison. See [the timing audit](movement-timing.md) for the evidence,
frame-stall/focus policy and remaining original-client calibration work.

ActionSound.ini selects sounds using the body, weapon family and action.
The equipped weapon tuple takes precedence over the authored 999 tuple.
Missing entries stay silent. Audio is decoded once through Rodio, the same
backend as the main client. Local sounds are centered, at the default 80%
effects volume. Missing files or an unavailable device do not stop the game.

The source was taken from the main client's movement, appearance, action-sound
catalog and native audio code, with networking, other actors, music and effect
systems left out. No sound files are included in this repository.
