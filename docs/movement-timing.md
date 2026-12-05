# Movement and animation timing audit

The owner reported that the rewrite looked faster at 144 FPS and faster than
the original client. This audit covers all currently implemented local actions:
idle, paired walking/running, jumping, turning, held input, stopping and focus
changes. Combat, emotes and additional original idle variants are not implemented.

## Corrections

Simulation now uses fixed 10 ms steps, independent of the number of redraws.
Held input and queued jumps are evaluated inside those steps. Position, jump
height and progress within the same action are interpolated for rendering;
different animation actions are not blended together. Footstep event detection
runs on simulation updates, not once per rendered frame.

Movement segment times use Duration rather than repeated floating-point sums.
Ordinary frame stalls up to one second retain their elapsed simulation time.
Larger gaps are treated as suspension; focus loss clears held/queued input and
pauses simulation, and focus gain resets the wall-clock origin. Rendering and
the presentation clock pause together. Startup interpolation time is monotonic.

Walking/running no longer use the inherited hardcoded 3/6-cell-per-second rates.
Each foot action uses its own loaded C3 frame count and Action.dat interval,
including the existing body/weapon/paired-action fallback rules. For the current
body-3 character and dual-blade profile:

| Action | Loaded clip duration | Previous movement duration |
| --- | --- | --- |
| Idle 100 | 1386 ms | Already elapsed-time based |
| Walk 110 / 111 | 525 ms each | About 333 ms per cell |
| Run 120 / 121 | 200 ms each | About 167 ms per cell |
| Jump 130 | 825 ms clip | Existing distance-dependent travel duration |

The former mapping compressed walk/run clips into shorter steps: 1.575 times
the walking cadence and 1.2 times the running cadence for this profile. These
values come from the loaded original assets, not an arbitrary global slowdown.
Other appearances use their own selected clips and intervals.

Space now clears held input and queued jumps before finishing the current
segment. Holding the walk/run toggle no longer flips the mode on key repeat.
Ctrl+F6 cycles rendering caps through 30, 60, 144 and display-paced operation; the
title displays the active cap, FPS and frame time. This cap does not select the
simulation rate. Drawing can still stall on synchronous texture loading.

## Original-client evidence and remaining fidelity work

REA 7.0.0 complete dossiers use the frozen Conquer.exe SHA-256
`97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89`.
Evidence remains in `private-validation/protocol/static-client`.

- 0x4a4082 dispatches native action states to separate handlers.
- 0x4d64a6 alternates native run actions 120/121 during route traversal.
- 0x4d6d5c prepares action 110 and the next movement endpoints.
- 0x4d6669 selects jump action 130 and computes its target/facing.
- 0x4d5660 chooses idle 100 and also contains conditional/random idle variants
  101/102/103 and other state-dependent animations missing from this sandbox.
- 0x4d55fb changes native action/facing and resets relevant movement endpoints.

These state handlers and asset timings do not establish the entire native
animation scheduler, status-dependent movement rates or exact live travel time.
The rewrite's existing jump distance/duration formula and arc are retained;
their precise original-client calibration remains pending. The original idle
variants, action-specific speed modifiers, turn presentation and heard footstep
alignment still require comparison against the original. Do not describe this
audit as complete animation or original-client parity.

## Verification

Headless timing tests compare 5/30/60/144/240 FPS schedules, mixed held steps,
walk/run switching, jumps, idle transitions, facing and action-instance events.
They also cover frame stalls, suspension, invalid deltas, paired foot durations
and interpolation across action changes. A separate direct-delta test checks
equal travel distance at 30/60/144/240 FPS.

`--check-assets` uses the actual map, collision, character motions and sounds.
It compares walk/run action order and completion ticks, jump landing/peak/ticks
across the five schedules, checks all sixteen supported action poses and prints loaded clip
durations. It does not open a graphics window or certify sound playback.

```powershell
./scripts/windows/run.ps1 -CheckAssets
```

```sh
bash scripts/linux/run.sh --check-assets
```

For interactive comparison, follow the same route at each Ctrl+F6 cap and compare
travel time, foot cycles, short/long jumps, landing, Shift-click turning, Space,
held Ctrl-click, mode switching and focus loss/resume. Keep original-client
speed comparison separate from proving redraw-independent simulation.

The final build passed 94 workspace tests, formatting, Clippy with warnings
denied, the Windows MSVC type check and native Windows executable linking.
All four supported bodies passed the expanded original-asset checks on map
1002, including movement timing, six action poses, jump landing, decoded sounds
and minimap validation. The owner closed the updated test window; it is left
closed. Interactive FPS-cap and exact original-client comparisons are separate
from those headless results.

Online step boundaries hold the completed finite foot/jump pose until the worker
publishes its next step or explicitly clears it. Do not infer an idle action from
redraw time passing the endpoint: that creates a short idle flash between cells.
Finite body/attachment sampling clamps to the last authored frame, not `count -
f32::EPSILON`, which can round back to count and wrap to zero. Network pacing and
authored durations are unchanged; independent idle/effect loops still use time.

The network presentation now keeps one previous step and samples 20ms behind
wall time to hide ordinary socket polling jitter without predicting unsent cells.
Small lateness carries the prior deadline, capped at 50ms or half the clip,
whichever is smaller; long stalls still emit only one new step and reset timing.
A deterministic test crosses 207/416ms polls at constant speed for 200ms clips.
Corrections erase both current and previous presentation history immediately.
Online scene image decoding now uses a bounded worker and nearby prefetch;
GPU uploads remain on the render thread with a small per-frame result budget.
