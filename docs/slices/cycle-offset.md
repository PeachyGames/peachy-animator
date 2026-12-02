# Cycle Offset authoring — November 16, 2026

## Nonlinear transitions and outside seeds — December 2, 2026

The continuation from `704ed31` adds nonlinear inner-loop transitions and genuine
outside-key selection. Native v23 /64 commands /25 MCP tools are unchanged.
The same planner, Session previews/history and MCP operations serve both paths.
Final source checks pass 41 engine, 18 desktop workspace-event, six MCP unit and
four actual-stdio tests, formatting, all-target Clippy, workspace build and seven
architecture checks, with at most two workers.

If all genuine seeds lie inside the visible requested loop, the exact equal-valued
endpoint keys define the affected source. Outside key times/values remain fixed.
Adjacent curves can change: the prefix Bezier keeps its far-left control while
its near-right control projects onto the new start tangent. The outgoing closing
curve follows the new loop-start curve kind, preserving an old far-right Bezier
control when present or using the calibrated default for old Linear/Stepped
curves. Phase zero restores the original raw full track, including curve bits.
Degenerate or nonfinite tangent solutions refuse atomically.

Any genuine seed outside the visible range selects **one global range for the
whole action**: 0..animation duration, determined by the longest track. This also
applies to selected tracks whose own keys stop earlier. The same requested bounds
remember that fallback after reselection inside. Querying every shown key reports
eligibility without choosing fallback. Known generated seams are classified
before cohort recapture and cannot trigger fallback or seed a second offset.

Global fallback accepts sparse equal-ended sources with held head/tail gaps.
It retains all authored anchors and adds no range-boundary keys before an anchor
reaches/crosses the end. A last authored anchor landing exactly at the global end
stays genuine there; its generated start seam is fake. After strict wrapping,
the source terminal's cyclic held gap becomes Stepped when internal. All source
first/last values must match, including sparse sources. Whole-period no-ops retain
current raw keys and redo; inverse movement to phase zero restores originals.
Stale validation binds the complete remembered track and global animation extent,
including changes to an unselected longest track. Pending poses, fixed-base
preview, cancel and Undo/Redo keep their existing shared protections.

Installed Spine 4.3.26 controls use nine original seven-Bone fixture clips at
60 FPS and one original blue-cutout PNG. With visible bounds .25..1.25, the driver
source is `0/.25/.5/.95/1.25/1.5 => 101/8/30/−18/8/101`; a follower extends the
animation to 2 seconds. Accepted black-box results include:

| Control | Installed result |
| --- | --- |
| Driver outside key at 0, +.4 | Six authored keys at .4/.65/.9/1.35/1.65/1.9, original values, no 0/2 seams |
| Repeat +.1 with the same visible bounds | 0:101 Stepped; .5:101; .75:8; 1:30; 1.45:−18; 1.75:8; 2:101 |
| Fresh selected last key at 1.5, +.5 | Same raw keys as total .5 above; last authored selection is genuine at 2, generated 0 is fake |
| Total +.6 | 0:63.79995; .1:101 Stepped; .6:101; .85:8; 1.1:30; 1.55:−18; 1.85:8; 2:63.79995 |
| Driver outside key at 0 plus follower inside key at .65, +.2 | Both tracks use 0..2; driver remains six sparse keys and follower has seven, seam −70.06666 |
| Unequal source first/last values | Visible refusal, “To offset, the first and last keys must be the same.”; export unchanged |

The curved-seam +.5 control keeps prefix handles `[.03,130,.16666667,18.02382]`
and closing handles `[1.3333334,−6.925854,1.45,65]`, with seam value 5.784454.
Actual Peachy native input passes that nonlinear +.5 drag, one-step Undo/Redo
and Save; authored keys/handles match the installed export within maximum absolute
error **1.1649169920247e−5**, below the existing 0.0001 calibration bound.
Native outside key at 0, +.4, then the same key at .4, +.1, proves retained effective 0..2
with requested .25..1.25, six sparse keys then seven with fake seam at 0/genuine end at 2,
and exact one-step Undo/Redo. Its maximum installed-reference error is
**4.768371586e−8**. Real Cmd selection of the outside driver key at 0 plus inside follower at .65,
then +.2, gives both tracks effective 0..2 and exactly two selected mapped targets;
its maximum reference error is **1.9799804676e−6**. These native controls all use
the same 0.0001 bound.

Save/fresh-process recovery restores the complete typed Document, one image and
no Undo/Redo, dirty state, Offset memory or pending edits. The
[editable nine-clip native result](../../examples/peach-bot/cycle-offset-transitions-native.peachy)
passes nine clips ×52 external-runtime samples, **468 poses at 0.001**; maximum
world error is **1.948218692859882e−5** and Region error is
**1.52587890625e−5**. All owned reference/native processes are closed. Original
reference [baseline](../evidence/cycle-offset-domains/reference-transition-baseline.spine)
and [result controls](../evidence/cycle-offset-domains/reference-transition-results.spine)
are retained with the [current receipt](../evidence/cycle-offset-domains/receipt.json)
and [standalone review](../evidence/cycle-offset-domains/index.html). The prior
inner-loop fixture remains a historical regression. No new full suite or
hosted-CI result is claimed.

Other timeline families, open loops, degenerate/nonfinite tangent cases, full
marquee/Graph and visual parity, broader context/history equivalence, the live
desktop MCP bridge remain gates; hosted CI remains unverified. Chris requested
direct `main` integration of the locally verified checkpoint. The dated
sections below preserve their earlier acceptance scopes and counts.

## Closed inner loops — December 2, 2026

This is the earlier `704ed31` checkpoint. Its outside-seed/nonlinear restrictions
are superseded by the continuation above; its four-clip native/runtime proof
remains separate.

The shared planner now accepts a closed loop inside a longer Bone scalar track.
It requires exact keys at both explicit bounds with equal endpoint values.
Immutable prefix/suffix buffers preserve every outside key's time, value and
curve bits; original-curve memory stores only the inner loop, while stale checks
still bind the complete current track. Whole-period no-ops slice only the current
inner keys, and phase zero reconstructs the exact original full track. Receipts
contain only inner affected keys and loop boundaries. Queries mask outside keys;
action requests containing outside seeds refuse atomically.

Installed Spine 4.3.26, original fixture at 60 FPS: range15..75, source driver
times0/15/30/57/75/90 and values101/8/30/−18/8/101. A selected Frame30 key moved
+12 frames. Export gives times0/15/27/42/69/75/90 and values
101/−9.33333/8/30/−18/−9.33333/101; the follower is unchanged. The first attempt
missed the key after the field blur changed timeline geometry, so only the
positioned control is accepted. A separate outside Frame0 seed offsets the full
0..90 track; Peachy's explicit-range action does not yet infer that fallback.

Fresh driver-only Stepped controls confirm +36 (cut within the held interval),
+24 (jump at loop start), −12 (backward wrap) and +60 (all four source clips
unchanged after expanding omitted zero defaults). Regression samples inspect
the actual f32 anchor and its immediate predecessor/successor, rather than
skipping discontinuities or treating rounded frame labels as exact times.

If keys follow the loop, a non-Linear outgoing end curve currently refuses:
its native transition handling remains uncalibrated. Missing endpoints and
unequal endpoint values also refuse. This is a bounded extension, not open-loop,
outside-seed inference, all-timeline or live-GUI-MCP parity. The older November
counts and limits below describe their original checkpoints. Current checks,
native application acceptance and cleanup are in the
[receipt](../evidence/cycle-offset-domains/receipt.json) and
[standalone review](../evidence/cycle-offset-domains/index.html).

**Historical November 16 bounded native/engine/MCP Offset checkpoint verified; full parity remains
open.** Native v23 and 64 persistent commands are unchanged; the current
25-tool server exposes `offset_animation_keys` and `reset_cycle_offset_memory`
through the shared Session boundary. See the [MCP contract](../MCP.md). These
operations add no document format, persistent `Command` or engine I/O. Desktop
integration passes the closed Bone scalar scope below on Desktop `dc60e423…b2998`.
Ordinary retiming remains separate, and the overall Spine-parity goal stays
active. See the [native UI evidence](../evidence/cycle-offset-ui.json) and
[earlier foundation evidence](../evidence/cycle-offset.json).

## Shared boundary

The independent [planner](../../crates/engine/src/cycle_offset.rs) exposes
`CycleOffsetPlan::capture(document, animation, keys, range)` and
`capture_with_memory(..., memory)`. `CycleOffsetRange { start, end }` and the
`advance(document, delta)` delta use animation seconds. Advancing produces a full
candidate `CycleOffsetOutcome { document, memory, keys, boundary_keys, phases, mappings }`;
the pure planner publishes nothing. Keys follow first-requested track order,
then time. Boundary identities are not a native selection-policy instruction.

Outcome and receipt `mappings` contain only requested seeds, in request order:
`CycleOffsetKeyMapping { source, target: Option<AnimationKey> }`. Targets follow
original-anchor lineage at the accepted phase, with the same checked wrapping
used for stored keys. They do not add delta to an already rounded current time.
Dense original phase-zero first/end seeds may map to the same accepted anchor.
A sparse last authored source landing exactly at the global end stays at that
end; a generated start boundary is not its selection target. `None`
means an ignored generated seam; it is not a request to select all affected keys.
The desktop maps selection/primary through these records rather than through
`keys` or `boundary_keys`.

`Session::cycle_offset_selectable_keys(animation, keys, range)` and the pure
engine query return actual-anchor IDs in input order, without a solve, mutation
or revision change. The desktop uses this shared mask for hit testing. Empty
queries are allowed; exact-ID, duplicate, unsupported-family and stale checks
remain shared. Known generated seams are excluded; an uncached track starts
fresh from its explicit current raw keys. No departed eligibility registry is
retained. Genuine outside keys are eligible, but queries do not infer the
effective action range.

`CycleOffsetMemory` is opaque, transient memory for one active canonical set of
property tracks, including animation and loop identity. Seed order/count changes
within that cohort retain its original curves and accepted phases. Repeated edits
recompute from those originals rather than accumulating generated seam keys.
Every context transition validates all old remembered tracks first. Shrinking
retains the surviving originals/phases and drops departed tracks. Adding any
new track, including returning a departed track, captures all selected current
tracks together at phase zero. Departed contexts are not automatically revived.
Phases describe each retained or newly captured origin. History can explicitly
restore an earlier snapshot.
Immutable source buffers are shared across those snapshots. No memory is
serialized into the saved Document. The requested visible range is distinct
from its effective range: an outside-seed fallback is action-wide and retained
for the same requested bounds. A global context also binds animation duration.

[Session](../../crates/engine/src/session.rs) provides `offset_animation_keys`
and `preview_offset_animation_keys` with the same animation/keys/range/delta
inputs, returning an accepted `CycleOffsetReceipt`. Previews use the transaction's
fixed Document, pending pose and memory baseline. Candidate validation and pending
reconciliation complete before publication. Commit makes one history step;
cancel restores the baseline. Undo/Redo snapshots restore pending state and
original-curve memory together. Failed calls retain the last valid preview and
redo. Cache-only capture and zero/full-period no-ops create no authoring history
or dirty state and preserve redo. `cycle_offset_memory` is read-only;
`reset_cycle_offset_memory` explicitly forgets origins and refuses during a
transaction.

## Current scope and refusal

Every requested identity must be an exact existing Bone scalar key. One or more
actual-anchor seeds select their whole property tracks; multiple seeds on one
property still offset it once. Known generated seams do not seed a track and map
to `None`, even in a mixed request. An all-generated request succeeds without
changing Document, pending values, memory, authoring history or redo; its affected
keys/boundaries/phases are empty. The MCP successful-mutator revision still
advances. Each affected source needs at least two keys and matching first/last
values. An inner loop requires exact keys at its finite nonnegative ordered
bounds. A genuine outside seed switches all selected tracks to the full global
range; a shorter sparse source may hold beyond its first/last key. Inner-loop
actions retain outside time/value data and reconstruct only adjacent transition
controls as described above.
Empty selection, other typed families, open loops, duplicate or unknown
identities, nonfinite inputs, degenerate/nonfinite tangents and collapsed/unrepresentable times refuse
atomically. This whole-track expansion is specific to Offset; ordinary
`MoveAnimationKeys` continues to address selected keys. Broader track types and
loop ranges remain temporary feature boundaries.

The current affected keys must match the memory's expected times, values and
curve-handle bits, with the captured animation/Bone names and FPS unchanged.
Global fallback also requires the captured whole-animation duration, even when
an unselected track supplies that duration.
An intervening affected edit/context change is explicitly stale; it never
silently becomes a new origin. Callers must explicitly forget and recapture.
Unrelated edits remain intact. Returning to phase zero restores original raw
keys/curves. Other phases wrap original points and generate loop-boundary values
and split curves through the existing shared sampler/subdivision helper.

## Historical reference observations and checks — November 16, 2026

Installed Spine 4.3.26 black-box probes use an original four-clip, two-track
fixture at 60 FPS. The first intended eight-key selection was not established:
its export moved only four driver keys. A later explicit marquee proves all
eight source keys selected and both tracks shifted. Qualified results are:

| Total movement | Driver keys / seam value | Follower keys / seam value |
| --- | --- | --- |
| +12 frames | 5 / 11.195514 | 5 / −16.49734 |
| +18, without reselection | 5 / −5.19033 | 5 / −24.695436 |
| +24, after deselect/reselect of all current keys | 4 / −16 | 5 / −4.999988 |

Original curves survive that reselection sequence. Three Undo operations restore
all four clips exactly. A separate plain-click control selects only the Linear
driver key at Frame 12/value 32, then offsets +6: the whole driver track becomes
Frames 0/6/18/42/60 with seam value 1.999998; the follower is unchanged. Selecting
all five current driver keys and moving +6 again retains its original source:
five keys at Frames 0/12/24/48/60, seam −4.000004. Exact key subsets therefore
seed whole properties without seed expansion alone resetting the origin.

Changing the affected set after driver-only +6 is different: a marquee of both
current tracks followed by +6 gives six driver keys and five follower keys.
The driver's old seam survives at Frame 6/value 1.999998; its new seam is
−4.000004, while the follower seam is 30.000004. Explicitly positioned input
confirms that expansion; three more moves still affect both tracks. A genuine
Tree-scoped shrink to driver retains its origins: six keys at
Frames 0/6/24/30/42/60 become six at 0/12/30/36/48/60, with the follower unchanged.
Returning both tracks rebases their current data, producing seven driver and
six follower keys, including carried old seams. The complete seven-step native
sequence is driver/both/both/both/both/driver/both, each +6 frames.
Earlier canvas clicks intended as subset changes actually still moved both;
they are not treated as shrink evidence. General context/loop changes and
intervening-edit policies remain broader calibration gates.

Additional no-history controls distinguish actual anchors from generated seam
keys. Original first0 and terminal60, tested separately, both follow the Frame6
anchor after +6; Backspace without reselection removes that anchor. Clicking a
generated zero after driver-only +6 and attempting +6 leaves the Document
unchanged. A nonzero closing end is ignored even when a genuine anchor occupies
zero; that genuine zero anchor can move. Returning to phase zero restores original
raw keys and terminal selectability. Offset Off/On recaptures current data:
another +6 then carries the previous seam into the interior. Attempts involving
Delete/Undo or an unselected key are not used to infer generated-key policy.

All sixteen focused [engine tests](../../crates/engine/src/cycle_offset_tests.rs)
pass, including requested-order mappings, f32 association, endpoint collisions,
the shared mask, fake-only no-ops, real zero/phase return and explicit recapture.
Native seven-step checks retain exact Document/memory snapshots through seven
Undo/Redo operations.
The retained native values/control points use a qualified **0.0001** approximation
bound. Sampling and the independently calibrated subdivision are approximate;
exact cubic inversion is not claimed. Separate mathematical tests cover
Linear/Stepped periodic sampling, negative/full-period moves and a nonzero range
that exactly fills its track; they do not close those native gates. Tests also
cover cohort-relative phases, stale raw bits, collisions, pending/history, fixed-base
previews, cancellation and redo-preserving no-ops. Existing history/preview/remap
regressions pass. Current combined checks02/03 pass six MCP unit/two actual-stdio
tests, Dopesheet43, key-drag4, clipboard45, Graph48, workspace16
and pane-resize5 (overlapping filters), formatting, all-target Clippy, workspace
build and architecture7. Final desktop Offset coverage passes **15 tests**, after
the fast-release correction; the earlier 12-case count is historical. No full
suite or hosted-CI result is claimed.

## Historical bounded Peachy native acceptance — November 16, 2026

Candidate02 passes actual OS input on Desktop
`dc60e423a84a6994d3bd026b6333cf3b030c364b5a611f3059b4146c3a7b2998`:
fast Offset and ordinary retime, mixed two-track movement with one Undo, only
mapped-seed selection, generated-seam hit rejection, explicit/automatic bounds
and Off/On recapture producing six keys. A pending **X25 on the same Bone** stays
live while timing changes; Escape and Save cancel an owned changed preview and
block continued held movement. Save excludes the pending value. At 1120×740,
Offset, Loop Start and End controls are accepted with manual Fit and a filtered
Tree; visibility of every Tree row is not claimed. Actual edited Save and fresh
reopen restore the exact Document with empty history, pending pose, Offset cache
and editor clipboard, plus one PNG. All owned processes are closed.
Native nonzero-loop wrapping remains a separate gate from the accepted bounds
controls.

The [native saved result](../../examples/peach-bot/cycle-offset-native-result.peachy)
has SHA256
`68126b9a56801e5be6a2e6b6ca641dfcf4145832bbddbe6f348d3e7239ed42a4`.
A separate **15-request actual MCP replay** constructs from a blank root through
97 commands, then applies the measured UI f32 deltas rather than rounded frame
labels. Complete Document, authored/applied/world poses including the pending
value, and reopened native-file data match exactly. MCP Save is byte-identical
to the native file. This is independent headless replay, not a live GUI bridge.

That exact native result passes **364 external-runtime poses** across seven
clips at **0.001** with Spine 4.3.13: maximum world error
**1.547993635142575e−5**, Region error **1.52587890625e−5**. Inputs and CLI remain
unchanged. This original Region fixture adds no mesh or private-asset coverage.

## Earlier protocol and foundation proofs

The final MCP metadata/reset study uses binary `ee0bebd0…a38f4` and **32 requests**
across two owned clients: three observer requests open only our public baseline
to obtain typed expected data; the independent author uses 29 requests and
constructs from a blank root through **97 commands**. No finished rig is an
authoring input. Original-boundary collisions, generated-seam `None` mappings,
fake-only no-op state, mixed mappings, native-toggle-equivalent reset and exact
Save/reopen pass. Both clients close, and inputs/binary remain unchanged. Its
saved result is SHA256
`050f5abd1ef2f98a8c9f9eb95a769a6109b526d71bfc9f8c588020bcfd3272ab`.
This is a separate protocol/source proof; the later native acceptance above
belongs to the distinct `68126` result.

The earlier foundation run04 on MCP `6e09bc36…94383` passed **276 requests**, **97 construction
commands** (57 public-lab commands plus 40 original cycle-clip commands) and
**11 atomic negatives**. It reproduces all seven native Linear stages and checks
pending/memory history, stale/reset recovery, no-op redo preservation and exact
Save/reopen. Inputs and binary are unchanged and the owned child is closed.
That earlier saved result has SHA256
`0316f8487a35701171c2f18b27c483d9a5b5beb47854534aaf03dca4c4cf3d73`.
At that checkpoint, all seven clips passed 52 CLI/external-runtime samples each,
**364 poses** at unchanged **0.001**: maximum world error
1.4148056052931679e−5 and Region error 1.52587890625e−5. This geometry comparison
does not accept desktop Offset interaction or the unmeasured native operations.
Its 364-pose proof covers `0316`, not the new `050f` saved result; no fresh runtime
comparison of `050f` is claimed here.

At that November checkpoint, remaining gates included native Stepped/negative/full-period/nonzero-loop cases,
broader selection combinations and intervening edits, broader typed timelines,
Shift/ripple/Adjust, editable Current, full toolbar styling and general
marquee/stacked Graph workflows. Canonical start targeting when one anchor
coincides with both boundaries follows engine wrapping; full native 0/end
unmerge selection is not directly accepted. Full history/context equivalence,
the live desktop MCP bridge and full Spine parity also remain open. The
[ordinary timeline](multi-owner-timeline.md) and
[grouped clipboard](grouped-clipboard.md) checkpoints do not substitute for them.
Only our code, ordinary mathematics and original input/output observations were
used; proprietary editor/runtime implementation was not inspected.
