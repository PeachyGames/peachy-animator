# Spine workspace and interaction parity

## Nonlinear transitions and outside selection — December 2, 2026

The continuation from `704ed31` keeps the existing Offset and Loop Start/End
controls. Genuine keys outside those visible bounds are eligible for Offset
selection. One outside seed switches all selected Bone/property tracks to the
full animation duration; selecting inside again with the same visible bounds
retains that context. The query mask itself does not choose a global range.
Only requested genuine seeds follow their mappings; generated seams remain
unselectable before cohort recapture. For sparse tracks, an authored last key
landing exactly at the global end stays selected there, rather than at its fake
start seam.

Inner-loop actions preserve outside key times/values while rebuilding adjacent
Bezier tangents. The prefix's far-left and closing transition's existing
far-right controls are retained; the near controls follow the new seam tangent.
The closing curve kind follows the new loop-start curve, with calibrated defaults
when the old outgoing curve was Linear/Stepped. Equal source endpoint values are
still required. Phase-zero restoration, pending edits, fixed-base preview,
Escape cancellation and one-step history use the shared Session boundary.

Installed 4.3.26 black-box controls use nine original clips. New workspace-event
coverage passes 18 cases, including actual mixed outside/inside clicks and
nonlinear preview/history; engine41/MCP6unit4stdio and the local source gates
also pass. Actual Peachy native nonlinear +.5 input, Undo/Redo and Save match the
installed export's authored keys/handles within 1.1649169920247e−5. The native outside
key at 0, +.4, followed by the same key at .4, +.1, retains effective 0..2 while
requested bounds stay .25..1.25: six sparse keys become seven, with a fake seam
at 0 and genuine end at 2. One-step Undo/Redo is exact. Real Cmd selection of the
outside driver key at 0 plus inside follower at .65, then +.2, gives both tracks
0..2 and exactly two mapped selected targets.
The two outside controls match installed data within 4.768371586e−8 and
1.9799804676e−6 respectively; all native comparisons use the 0.0001 bound.

Save/fresh-process recovery restores the complete typed Document with one image
and no Undo/Redo, dirty state, Offset memory or pending edits. The
[editable nine-clip result](../examples/peach-bot/cycle-offset-transitions-native.peachy)
passes 468 runtime poses at 0.001; all owned reference/native processes are closed.
See the [review](evidence/cycle-offset-domains/index.html) and
[receipt](evidence/cycle-offset-domains/receipt.json). Other timeline families,
degenerate/nonfinite tangent solutions, complete marquee/Graph and visual parity,
the live desktop MCP bridge remain open; hosted CI remains unverified. Chris
requested direct `main` integration of the locally verified checkpoint. The
November section below retains its historical evidence and counts.

## Bounded native Cycle Offset — November 16, 2026

**Native Offset acceptance passes on Desktop `dc60e423…b2998`**, retaining
**v23 /64 commands /25 MCP tools**. The Dopesheet has an Offset toggle and frame
Loop Start/End fields; blank fields use the full clip. Exact selected Bone seeds
offset their whole closed property tracks, while selection follows only mapped
requested seeds. Generated seams have no key hit in Offset mode. Fast coalesced
move/release works for both Offset and ordinary retiming, and the footer names
the active operation. Shared masks also filter keyboard selection without
restarting the Select All expansion phase.

Actual OS input verifies single/mixed two-track edits and one-step Undo/Redo,
same-Bone pending X25 retained through Y Offset, changed held preview/Escape,
continued-held blocking, Save cancellation/exclusion, off/on recapture, and
explicit/automatic bounds. At **1120×740**, Offset, Loop Start and End are visible;
manual Fit at 49% supplies the pictured camera. The Tree is filtered, Properties
scrolls, and this is not every Tree row or full stacked-Graph visibility. Fresh
native reopen restores the complete Document exactly, with empty history,
pending edits, cycle memory and clipboard, plus one image. All owned processes
are closed.

Installed 4.3.26 input establishes phase-zero endpoint aliasing, nonzero generated
seams, real zero anchors and off/on recapture. The same affected track set retains
origins despite seed order/count; shrinking keeps surviving origins and drops
departed tracks; a new/returning track rebases all selected current curves.
The shared operation remains limited to closed Bone scalar tracks exactly
filling explicit loop bounds. Other families, outside-loop/open tracks, native
negative/full-period/Stepped/nonzero-loop interaction and broader history/context
cases remain open. General marquee selection, Shift/ripple, Adjust, editable
Current, complete stacked Graph and the live desktop MCP bridge also remain open.
Offset's toolbar position, missing animation summary and connecting track bars
differ visibly from Spine; no full or pixel parity is claimed.

Final checks pass desktop Offset15, Dopesheet43, key-drag4 and clipboard45,
engine16 and MCP6 unit/2 stdio cases, formatting, all-target Clippy, workspace
build and architecture7. Filters overlap; no full-suite or hosted-CI pass follows.
The native result `68126b9a…42a4` has a separate **15-request actual MCP replay**
from a blank root/original PNG: complete Document and live pending authored,
applied and world poses match exactly; saved bytes match native. That native
seven-clip result passes **364 external-runtime poses at 0.001**, with maximum
world error 1.547993635142575e−5 and region error 1.52587890625e−5. This includes
untouched Stepped/nonzero-loop clips, not their native Offset interaction.

See the [native review](evidence/cycle-offset-ui.html),
[native scalar record](evidence/cycle-offset-ui.json),
[editable native result](../examples/peach-bot/cycle-offset-native-result.peachy),
[contract](MCP.md#closed-bone-track-cycle-offset) and [slice](slices/cycle-offset.md).
The earlier [foundation evidence](evidence/cycle-offset.json) keeps its separate
276-request/97-command/11-negative scope and
[authored result](../examples/peach-bot/cycle-offset-authored-bot.peachy).

## Adaptive minimum workspace — November 16, 2026

**Bounded native layout acceptance passes on Desktop `d1fc05d9…14e8`.** Adaptive
panel budgets retain a usable canvas and Tree while stacked animation views and
Properties scroll their content. At **1120×740**, native Dopesheet/Timeline leaves
a 206-pixel canvas; adding Playback leaves 293.71875 pixels in that measured
layout. Four complete Bone rows (0,3,4,5) remain visible in both cases. These are
specific layout states, not a guarantee that every view combination fits.

With two selected Bones, the keyed Dopesheet includes all seven property channels
per Bone, 14 total. Actual pixel-wheel scrolling exposes the last Bone4 ShearY
key and recovers the first Bone2 X key, both fully inside the rows clip. Document,
pending values, selection and redo remain exact through resizing, scrolling and
a foreground yield. Native key/nudge probes are undone back to the byte-exact
public `14f2e703…13a2` source. Closing Playback and expanding to **1500×960**
restores Tree, Properties and animation-view heights with measured zero deltas.
Custom divider-height retention has source/event coverage; the native expansion
probe verifies the default heights, not arbitrary manually resized preferences.

Focused checks pass workspace16, layout5, Dopesheet42, multi-Bone14, Graph47 and
Curves52, with overlapping filters; formatting, all-target Clippy, workspace build
and architecture7 also pass. The attempted `divider` filter matched zero tests
and provides no divider-test evidence. A separate combined-working-tree check
passes five `pane_resize_` tests; its eight engine Offset foundation tests remain
unfinished feature work, without Offset UI/MCP acceptance. This UI checkpoint adds no MCP or external
runtime run and does not change the pending-Undo policy. All owned GUI instances
are closed. Offset was unfinished at that layout checkpoint; its later bounded
native acceptance is recorded above.

The earlier `1558c256…5763` multi-Bone minimum capture below remains valid
historical evidence; the adaptive checkpoint addresses its tiny Tree/clipped
workspace limitation in the measured states. Full stacked Graph minimum layout,
complete group Properties beyond membership and broader docking remain open.
See the [before/after review](evidence/minimum-workspace.html),
[scalar evidence](evidence/minimum-workspace.json) and unchanged
[native source](../examples/peach-bot/multi-bone-native-result.peachy).

## Bounded multi-Bone authoring checkpoint — November 16, 2026

**Bounded native authoring acceptance passes on Desktop `1558c256…5763`, alongside
the separate actual MCP/source proof.** Ordered Tree Bone membership and primary now
travel together through selection history, number groups, remaps and gesture
contexts. Shared Session APIs compose explicit multi-Bone poses and keys before
one publication. Parent numeric typing affects all selected members; viewport
Translate uses one frozen evaluated frame and suppresses selected descendants.
The effective gizmo anchor can be the logical primary's highest selected
ancestor without changing selection order. Local movement follows each edited
Bone's frame; Parent and World use their shared engine conversions.

Installed Spine 4.3.26 reference controls separately establish Cmd-add behavior,
first-survivor fallback in three independent branches, effective ancestor anchors,
Parent numeric assignment to both ancestor and descendant, and descendant
suppression for all three Translate axes. Bones/Images compensation was off.
Reference processes are closed and exact source restoration is verified.
Some Rotate/Scale controls produced observations, but their general contract is
incomplete; Shear was inconclusive. They do not authorize group Rotate/Scale/Shear
implementation or acceptance beyond the bounded Translate/numeric workflow.

The original seven-Bone/three-clip study passes 104 actual MCP requests from a
blank root/one PNG, including 57 construction commands, 21 pose queries, four
atomic negative cases, pending/history, Auto Key and exact Save/reopen. Engine
group8/Session9 and MCP6-unit/4-stdio focused checks pass. All fourteen new
desktop event tests and the final affected-context, formatting, all-target Clippy,
workspace build and seven-crate architecture checks pass. The exact authored
result `f3bdde6a…0983` also passes 156 external-runtime poses at 0.001. These remain
the MCP-authored geometry proof; the later native-edited result has no separate
external-runtime comparison. Hosted CI has not passed.

The unchanged native build passes nine actual Tree selection states and three
viewport Cmd-add/remove cases, preserving ordered membership and logical primary.
Local/Parent/World Translate previews commit nominal 20-unit movements (actual
primary delta 20.000030517578125), each with one exact Undo. A selected descendant
keeps its local transform while its selected ancestor moves; the effective gizmo
anchors that ancestor. Changed held preview/Escape restores the exact baseline
and redo, continued movement stays blocked, and release permits a fresh gesture.
Parent numeric X assignment deliberately affects both ancestor and descendant.

Native pending values survive Save while staying outside the saved Document.
Global K and the full-set XY key button create the expected four keys; Undo
restores pending values and Redo restores the exact keyed Document. This is
Peachy's established pending-history policy, not a claim of exact Spine pending
Undo equivalence. At **1120×740**, Translate, XY fields/key, Auto Key, Key Edited
and all three axes controls are visible. The Tree is tiny and the rig is clipped;
this does not accept all Tree rows or a fully fitted rig at minimum size. Group
Properties currently reports membership, not complete group property controls.

Actual edited Save produces public native `14f2e703…13a2`; fresh-process reopen
matches the complete typed Document with empty Undo/Redo, pending and clipboard,
and one original image loaded. Separate actual MCP readbacks total **36 requests
and 14 pose queries**: two typed full-Document comparisons plus exact native Setup
and edited 0.5-second authored/applied/world witnesses. Both sides use production native
decoding rather than raw JSON decimal spelling comparisons. Queries are read-only,
sources stay unchanged and all owned native/MCP processes are closed.

Open the [baseline](../examples/peach-bot/multi-bone-bot.peachy),
[MCP-authored result](../examples/peach-bot/multi-bone-authored-bot.peachy),
[native-edited result](../examples/peach-bot/multi-bone-native-result.peachy) or
[57-command construction recipe](../examples/peach-bot/multi-bone-authoring-commands.json).
Exact hashes and scope are in [scalar evidence](evidence/multi-bone-authoring.json)
and the [native review gallery](evidence/multi-bone-authoring.html).
Group Rotate/Scale/Shear, non-Parent numeric operations, group numeric dragging,
general Shift-range, clipboard/selection overlaps, compound Graph/Deform editing,
Shift/ripple/cycle Offset, Lock/Sync and a live GUI bridge remain open. Full Spine
interaction parity and the overall goal are incomplete.

## Installed compound Bone/Slot/Region scope — November 15, 2026

**Bounded native Peachy acceptance now passes on Desktop `14b0575f…68d4`,
alongside installed Spine 4.3.26 calibration and shared source/MCP checks.**
Native v23 and **64 commands /19 tools** are unchanged. The original installed
compound fixture establishes these scopes in the active `clipboard` animation:

| Selected context | Observed Dopesheet rows |
| --- | --- |
| `follower` Bone, a directly owned sibling Slot, or true `follower_bar` Region | `follower` header, Rotate, keyed sibling RGBA rows (`follower_accent`, `follower_bar`, and `follower_zebra` in the four-slot control), Attach for `follower_bar`, plus global Draw order → Default |
| Unrelated `driver_marker` Slot | `driver` header, Translate Y and RGBA for `driver_marker`, plus the same global Draw order; the follower family is excluded |
| Unkeyed `follower_parent` Bone | Its empty Bone header and global Draw order; no empty scalar channels or descendant follower rows |
| Cleared selection | Both keyed Bone/Slot families and global Draw order; no empty seven-channel expansion |

These are compound presentation groups, not a conversion of Slot keys into Bone
keys. Switching the selected Region to `offset`, which has only Bone keys, shows
the follower header and Rotate without empty RGBA/Attach or DrawOrder rows.
Selecting the global Draw order Tree node retains the preceding follower family
in one capture and driver family in another; it does not force a global-only
row list in these observed states.

The installed Graph retains the compound row tree and displays the family's
Bone/RGBA curves together. Peachy's bounded typed-owner Graph does not yet
establish that complete compound display/editing workflow; visible curves alone
do not verify editing every timeline kind. Full visible Slot/Region properties,
parent-Bone pose-tool behavior and exact
row/header styling remain separate acceptance questions.

The four-slot discriminator resolves the observed ordering: the Tree lists zebra,
accent, bar and driver (indices 3/2/1/0), while the follower Dopesheet lists Rotate,
then all keyed RGBA rows in name order accent/bar/zebra, then the Attach row for
bar. Slot property families are grouped together, not interleaved per Slot or
ordered by the Tree's front-to-back list.

Installed export readback confirms that explicit `Slot: driver_marker` paste at
Frame 50 adds the red `follower_bar` RGBA key and retains its old target keys.
Other raw differences are native writer rounding, omitted defaults and metadata;
strict JSON equality is false. Installed Undo has visual evidence only.

Peachy's same-fixture before capture shows the actual visible `DrawOrderSlot:2`
with only global DrawOrder rows and an unchanged complete Document. The final
native build passes actual visible Slot and true Region family scopes, global
root retention, explicit Slot-color paste with complete-document Undo/Redo, and
12-key movement by five displayed frames matching the complete MCP document.
The additional [native Slot-color paste capture](evidence/compound-dopesheet-slot-paste.png)
shows the explicit driver target at frame 50; its complete-document comparison
and Undo/Redo are recorded separately from the pictures.
A changed held preview followed by Escape restores the baseline, all 12 IDs,
primary and redo; continued movement stays blocked until release. At
**1120×740**, all 12 full 9×9 key targets lie inside the rows clip with the
original image loaded. This checks timeline targets, not every Tree row: the
minimum capture has a very short default Tree pane, and pane sizing remains a
broader layout review item.

Actual edited Save and fresh-process reopen preserve the complete typed moved
Document, with empty history/clipboard and one image. The saved result is
`06d53f2e…07a5`. A separate 10-request actual MCP process opens that native save,
matches the complete moved Document and checks visibility in six samples around
the moved attachment boundaries, leaves
the source unchanged and closes cleanly. The earlier 44-request original MCP
recipe and source checks remain separate evidence. All owned instances are closed.

See the [before/after review](evidence/compound-dopesheet.html),
[scalar results](evidence/compound-dopesheet.json),
[original construction recipe](../examples/peach-bot/compound-dopesheet-authoring-commands.json),
[move recipe](../examples/peach-bot/compound-dopesheet-move-commands.json) and
[native saved result](../examples/peach-bot/compound-dopesheet-native-result.peachy).

Native cancellation starts with empty pending edits; nonempty pending,
inactive-owner and remapping guards have headless coverage. These finite checks
do not establish general Tree multi-selection, recursive descendant or mixed
Deform scope, every Sync/filter mode, Shift/Offset, compound Graph editing,
pixel equivalence or full Spine interaction parity.

## Verified bounded leaf target routing — November 15, 2026

Desktop `58255481…a4c19` passes all five native owner cases against complete MCP71
typed documents: NoOwner/original, explicit other Bone, cross-animation NoOwner,
the actual visible `DrawOrderSlot:1` row→Bone4 and true Region→Bone4. Native Paste
retains the original two IDs and leaves incoming keys unselected; direct Cut
removes originals and two Undo operations restore baseline. Other/cross/Slot
cases Undo exactly. Native Redo is not claimed; MCP/headless Undo/Redo passes.
Region selection prunes unrelated Driver keys and uses Bone4 property rows.

Native Save of the same-name Region/clip1 case is byte-identical to the public
[MCP leaf lab](../examples/peach-bot/leaf-clipboard-bot.peachy). Fresh reopen restores
the complete typed Document with empty history/clipboard and one image; old OS
Paste cannot recreate a source receipt. Three OS screenshots were inspected and
all owned processes are closed. Inventory stays v23, **64 commands /19 tools**.
See [scope](slices/leaf-clipboard.md), [review](evidence/leaf-clipboard.html) and
[scalar evidence](evidence/leaf-clipboard.json).

At that leaf checkpoint the visible Slot's Dopesheet still had global DrawOrder
scope. The [accepted compound section above](#installed-compound-boneslotregion-scope--november-15-2026)
now closes that bounded presentation/native acceptance gap. Full Region pose
controls/picking, general Tree multi-selection, compound Graph editing and exact
header styling remain open. The leaf checkpoint adds no native inactive/pending/
constraint-remap or minimum-window claim; those guards have headless coverage
and prior grouped minimum evidence stays separate. General Tree/Shift/Offset/
Lock/Sync remain open.

## Verified bounded grouped clipboard — November 15, 2026 follow-up

Current inventory is **64 commands /19 tools**, native v23 unchanged. Desktop
group Copy/Cut/Paste uses portable globally relative entries and editor-session
source-owner bindings. Its new OS envelope is version 3; version 2 leaf payloads
remain unchanged. Shared engine/MCP paste accepts explicit complete target maps.
Actual MCP run02 passes 57 requests and focused four-unit/two-stdio checks.
Separate target/cross-animation exports pass 208 runtime poses at 0.001; that
geometry evidence does not establish mouse/keyboard behavior.
Final checks05/06 and **bounded native acceptance pass**, including the subsequent
minimum-window and Save/fresh-reopen checks on unchanged Desktop87ee.

Final Desktop `87ee7d48…dee59` now passes four-key/two-entry Copy, Cmd-toggle and
ruler Frame 50 selection/primary retention. Paste creates 50/70 and 57/80 while retaining
original IDs/primary; document generation correctly changes. One Undo/Redo is
whole-document exact, with Undo's established transient-selection clearing.
Independent fresh Paste→Cut removes the original four only; two Undo operations restore
the baseline. Group Paste with Tree bone 1 still targets original bones 2/4 and preserves
Tree selection; Cut/Delete without shown selected keys do not edit. Cross-
animation paste retains source 0 bindings, leaves clip 0 unchanged and undoes
exactly. A separate leaf-v2 control passes Copy2, original selection retention on
Paste, Cut of the originals and exact recovery after two Undo operations.
At 1120×740 all eight key rectangles are inside RowsClip and full original artwork
is loaded/fitted, with actual OS-window proof. Native CmdS clears dirty state;
fresh-process reopen matches the preclose typed Document exactly, with empty
Undo/Redo/clipboard and one image. The [native saved result](../examples/peach-bot/group-clipboard-native-result.peachy)
pastes in clip 0; the MCP fixture pastes in clip 1. Saved-file versus preclose
diagnostic JSON has twelve decimal-spelling differences with identical f32 bits,
so raw-byte JSON equality is not claimed.
All owned processes are closed. The earlier `da1a1da` code-push checkpoint was
explicitly partial; this follow-up closes its two remaining native gates.

Installed group paste keeps original selected keys. Paste at 50 followed by Cut
removes the four original keys, leaving only driver 50/70 and follower 57/80.
Reselecting original bones in reverse does not reverse their identities; two
different selected parents map in the measured order. General Tree multi-selection
is absent, so the latter is available only through explicit MCP mapping. The
later leaf checkpoint closes bounded no-Tree source fallback. Accepted pasted
IDs are diagnostics, not automatic replacement selection. See
[scope](slices/grouped-clipboard.md), [review](evidence/grouped-clipboard.html) and
[scalar evidence](evidence/grouped-clipboard.json).

## Earlier multi-owner Dopesheet continuation — November 15, 2026

At `b45d18d`, the interface was **63 commands /18 tools**, native v23 unchanged. Shared
authored inventory drives bounded all-owner Dopesheet rows and ordinary mixed
selection/retiming. **Bounded native acceptance passes** on the original two-bone
scalar fixture, separately from MCP. Final blank-root/one-PNG MCP run03 passes
41 requests/25 authored commands, exact mixed move/history/reopen and read-only
errors; baseline/moved exports each pass
104 runtime poses. See [scope](slices/multi-owner-timeline.md),
[review](evidence/multi-owner-timeline.html) and
[scalar evidence](evidence/multi-owner-timeline.json).

Actual Cmd-selection spans three keys on bones 2/4; a +5 displayed-frame move
matches the shared command at accepted raw delta 0.083333320915699, with one-step
Undo/Redo. Held Escape restores document, selected keys/primary and redo; held
movement stays blocked until release, then a fresh gesture works. Pending state
is empty here; nonempty preservation is headless-only. Cmd+A/Delete/Undo restores
all eight keys and leaves the other clip unchanged. Graph follows the selected
key's owner/channel while Tree holds the animation; owner-header pruning and
Space clear remove stale context. All eight targets remain visible at 1120×740.
Mixed Copy refuses with document/selection/redo/internal clipboard unchanged.
Native Save/fresh-process reopen preserves the full edited document with empty
history and one image; the public baseline source remains unchanged.

Installed 4.3.26 establishes selected-key +5 movement, exact Undo, one clipboard
origin across two bones, single-property Shift and bounded repeated Offset.
Offset reselection is not a general reset contract. Group clipboard, Shift/Offset,
Lock/Sync, general Tree multi-selection and simultaneous curves from multiple
owners in Graph remain separate gaps.

## Earlier Slider source and creation continuation — November 15, 2026

The installed 4.3.26 reference now establishes New → Slider prepend/automatic
numeric naming, the source Bone/Property/Local arrangement, paired source and
target endpoints, and derived Frame at the Slider's own constraint turn. The
own-turn probe displays Frame **27**; resampling the later final source rotation
would incorrectly display **81**. First source assignment uses Rotate/Local and
source 0..100; Scale X/Y defaults are 1..2, and the other properties use 0..100.
Property changes preserve target endpoints and recall a process-view source pair
shared across Sliders/bones. Process restart resets nonactive remembered choices;
controlled same-process Save/Open preserves distinctive Source Min **8**.

Clear preserves the hidden manual baseline. A genuine Setup Mix edit first
captures the preceding eligible sampled Time; unchanged entries and incoming
zero Mix do not force a new source calculation. Range/Local changes do not
capture. The native ordering probe's genuine Mix 50% edit captures **0.45 seconds**;
unchanged Mix 100% leaves the zero baseline. Endpoint equality repairs source span
to **100** and target span to the
reference duration; reversed intervals remain reversed and zero-scale SourceMax
stays blank until explicitly resolved. See the [precise contract](slices/slider-constraints.md#source-and-creation-continuation).

Shared commands, identity receipts, mapping/own-turn queries and source choices
are implemented at **63 commands /17 tools**. The 141-request actual MCP study and
15 retained poses pass; external geometry covers 104 poses at 0.001. First-build
native New/Undo/Redo with selection clearing, typed Frame45, follower assignment
and Time-only deletion pass. Final native Scale X/Rotate cache switching, all four
typed range endpoints, Local/Clear, genuine Mix/Clear capture and divider widening
pass. At1120×740 the fields remain reachable; actual SourceMax2/Undo is exact.
Draft99/Save excludes the draft and shared decoding confirms the saved document.
Actual Cocoa Open restores canonical data/one image/empty history, recalls Min8
after a property switch and Undo restores canonical bytes/no dirty state.

The [canonical editor capture](evidence/slider-source-editor.png) shows
Rotate10..100 → Frames20..90; the [cleared capture](evidence/slider-source-cleared.png)
shows a separate edited Local-false clear/baseline35.56 case. The
[fitted minimum capture](evidence/slider-source-minimum.png) shows full original
art at180%, one image and empty history. It is separate from the endpoint-edit
witness. A separate final-build native held-range check now changes Source Min
**10→13** with `active.numeric=false`, preserving hidden Time, Mix, pending poses
and selection. Escape while held restores the exact document and redo;
continued movement stays blocked until Primary Up. A fresh gesture commits with
exact one-step Undo/Redo. The [changed preview](evidence/slider-range-drag.png)
and [Escape restoration](evidence/slider-range-escape.png) pair records those
states. The earlier November 15 field-stayed8 attempt remains an excluded,
unchanged trial. Foreground guards remain active, no other-app
input occurred, all owned windows are closed and reference bounds are restored.
Current checks are63 engine/33 desktop/16 schema/6 stdio, plus overlapping Session
checks and fmt/Clippy/build/architecture. Exact styling and broader parity remain
open. Source interchange geometry passes but strict authored equality fails.

After final object-only range-wire hardening, a fresh native read-only reopen on
binary `6b638bb1…be3f` verifies the normal foreground window, one image, empty
history, no evaluation error, unchanged public project and exact owned closure.
Detailed source interactions were on `61db0591…5a867`. The separate held-range
replay on `6b638bb1…be3f` closes that specific input gap; it does not imply a
broad interactive replay or pixel parity. Final MCP run04 repeats141
requests/15 samples and the same canonical hash; a separate10-request range-wire
test proves strict rejection and exact valid-object Undo.

## Manual Slider controls and Graph — November 15, 2026

At the verified manual checkpoint, Slider Properties follows the Frame/Mix arrangement: referenced
Frames at the project FPS, unbounded signed Mix percentages, independent key
buttons, Setup Loop/Additive and a disabled source selector. Time/Mix share typed
Dopesheet rows, Graph selection, frame/percent numeric handles and clipboard
operations. Source selection/ranges/clear and creation are verified within the
bounded continuation above; exact styling remains a gap.

Actual native input verifies Frame45 and Mix−50% pending poses outside Save,
independent keying and K, pending-restoring Undo/Redo, Auto Key's atomic pending
flush, Frame120 beyond the referenced end, Setup Loop/Additive and signed Mix.
Owned draft Save discards uncommitted text; stale Enter cannot apply it. Held
rails and Graph tangents cancel on Escape, block continued movement until release,
and restore history. Hiding/reactivating only the task-owned app verifies focus-loss
cancellation. Both controls remain reachable at **1120×740**.

Graph checks verify Time handles in referenced Frames, host X in Frames, tangent
commit/Undo, key-value drag cancellation, and actual typed Time Copy/Paste/Delete
with Mix unchanged. Undo clears key selection; tests reselect the actual marker
before continuing. Unchanged-time Q preserves pending work; an actual cursor move
clears it. These are observed workflows, not general native interaction identity.
Native edits return to the MCP-authored canonical lab; independent native rig
creation is not claimed. The final rebuilt public lab reopens with one image and
empty history, advances playback to 0.224702 seconds, then stops/resets to 0. All
owned windows are closed. Installed-editor geometry passes with documented lossy
Bezier conversion. See the [bounded contract](slices/slider-constraints.md) and
[review gallery](evidence/slider-constraints.html).

## Workspace divider input — November 15, 2026

The canvas now leaves the nearest right pane's native egui resize grab band to
the pane. Only its click/drag input rectangle is inset; the full painted
viewport, Fit, scene/mesh projection and the 320-pixel minimum viewport budget
are unchanged. The same stable canvas input owner handles drags begun inside,
including continuation across the strip. With no right pane, the full viewport
accepts input. No arbitrary resize width, docking model or saved workspace
preference was added.

Actual native input on the rebuilt editor verifies all three Tree grabs at
**−2, 0 and +2 logical points** from its border, preserving document, history and
selection. Properties resizing then exposes the complete six-row mapping table
and Options; held Mix/Escape still works after resizing. The updated
[full-table capture](evidence/transform-mapping-editor.png) records that layout.
Five focused whole-workspace tests cover all three Tree/Weights-only/Curves-only
grab starts, view-only pending/history preservation, within-session released-size
persistence, minimum layout and an owned canvas Move continuing across the band.
Weights/Curves divider coverage is **headless only**; native checks here establish
Tree and Properties behavior, not every pane or cross-restart docking.

The same regression sweep found old Deform key/Delete capture targets below the
visible inspector. They now report only positive, finite visible intersections.
The existing weighted/unweighted keying test wheels the actual Properties pane
until the button is visible and checks every reported key/Delete target against
the clip before clicking. Shared keying behavior is unchanged. Native input on
an original converted **unweighted** mesh verifies Arrow Right posing, Key/Undo
restoring the pending pose, and Properties shrinking with pending pose/redo intact.
Offscreen key/Delete targets disappear; an actual 80-pixel wheel reveals Key,
then Key/Delete returns to the baseline document. Source artwork is unchanged
and the owned window is closed. Weighted/unweighted cases retain focused event
coverage; this new native replay does not establish weighted-mesh input parity.
All final affected checks pass: 5 pane, 26 Transform, 40 Weights, 52 Curves and
26 Deform tests, formatting, Clippy, build and the architecture check.

## World Translate X to Rotate mapping — November 15, 2026

**Bounded native/MCP acceptance passed.** Installed Spine
4.3.26 shows Source/Targets links, expandable Offset and Mix groups, a six-row
Properties table and Options. Peachy follows this arrangement for the bounded
world-space **Translate X → Rotate** mapping: source Min/Max on the left,
target Min/Max on the right, independently drawn colored nodes/connection,
Rotate mix as a percent number and slider, and Clamp. Expanded Offset contains
paired **Translate X/Y** numbers and sliders; it does not expose the ineffective
Rotate offset for this cross mapping. The rails extrapolate beyond their nominal
−50..50 span without clamping or rounding existing values.

All four endpoint controls use shared engine range queries and semantic edits,
also available through MCP. Equal endpoints repair Max to Min+100; reversed
ranges remain reversed. Raw zero scale displays a blank, undefined Source Max.
Only genuine finite text resolves that endpoint; focus/no-op entry never invents
a range. Numeric/slider previews own one frozen Session transaction, preserve
unrelated pending poses and block a canceled held primary pointer until release.
The Properties table and paired Offset row scroll horizontally in a narrow Tree;
this preserves legible controls instead of reproducing native tiny-field
truncation. The outer Properties scrollbar reserves its own hit area.

Actual native input has verified range repair/reversal, Clamp, Mix 50%, exact
one-step Undo/Redo, held Escape and secondary-button blocking, Offset X 12.5 and
an extrapolated rail value of 77.1028 with cancellation, owned-field Save/stale
Enter protection, and exclusion of a pending 13.5-degree bone pose from Save.
The saved native outcome matches the independent MCP-authored canonical data.
The rebuilt native editor also verifies a coalesced right-edge Mix drag to 0.92
and Escape, untouched zero-scale Source Max preserving redo and typed 0 repairing
Max to 100. At **1120×740**, actual scrolling reaches Source Min, Target Max,
Clamp and Offset Y; edits undo exactly. A fresh public-lab process starts with
no history and loads its one original image. Playback advances from 0.244 to
1.025 seconds with Loop enabled, then Q stops at time 0; boundary wrapping was
not observed. All owned GUI instances are closed. Whole-workspace tests cover staged and coalesced press/
move input; the affected 26 Transform, 39 Weights and 51 Curves checks, formatting,
Clippy, build and architecture checks pass.

See the [capture gallery](evidence/transform-mapping.html),
[original public lab](../examples/peach-bot/transform-mapping-bot.peachy) and
[measured contract](slices/transform-mapping-authoring.md). The workspace
continuation above resolves the former shared-edge Tree resize gap; general
docking and cross-restart workspace persistence remain outside this acceptance.

Other cross-property destinations, local/additive modes, connection creation/removal,
Properties Match and Transform timelines remain outside this slice. Existing
same-property mappings retain their supported evaluation and read-only mapping
metadata. No complete Transform or pixel parity is claimed. This supersedes the
November 9 Properties checkpoint below within the stated scope only.

## Multi-vertex Direct weights — November 15, 2026

The installed 4.3.26 reference shows a dedicated Weights column, explicit
vertex selection, bone-list asterisks and a blank Weight field for mixed values.
Peachy now supports click/box/additive/Select All for one mesh and one bound
bone, absolute numeric/slider edits and cumulative vertical viewport dragging.
Weights sits left of Curves/Tree; both panes remain visible above the full-width
Dopesheet. Native format **22** is unchanged; the shared boundary exposes
**52 commands / 12 MCP tools**, including raw mixed/uniform weight readback.

Actual native input verifies typed 50 and history, a blank mixed held field,
clamp/reversal to approximately 6/7 with original recipient ratios and one Undo,
Escape/marquee held-input blocking, all-six skip-sole editing and ordered sparse
insertion at bone-local `[0,0]`. Save excludes a pending 13.5-degree pose.
Corrected native/MCP outputs match the public lab exactly. A fresh no-history
open verifies early Cmd release, mixed display, both panes and looping playback.
At 1120×740, the viewport stays 320 wide and checked controls are not clipped.
All owned GUI instances are closed. See the [capture gallery](evidence/weight-multivertex.html),
[scalar evidence](evidence/weight-multivertex.json),
[contract](slices/weight-multivertex.md) and
[original public lab](../examples/peach-bot/multi-weights-bot.peachy).

Installed-editor import controls establish that influence order must remain
consistent across vertices: an order-only B,A→A,B repair imports, and consistent
nonnumeric C,A,B also imports. New sparse insertion preserves old entries using
an independent per-mesh precedence extension. Editor export rejects precedence
cycles before writing; Runtime preserves raw arrays. The exact final Editor
artifact passes the 52-pose roundtrip within 0.001, with native zero pruning and
weight rounding explicitly recorded rather than treated as lossless authoring.

Auto/Smooth, brushes, locks, Update, multiple selected bones, sparse Deform-layout
remapping, Pies/overlay controls and exact styling remain open. General vertex
selection in other tools and arbitrary docking are separate gaps. The November 6
weight checkpoints below remain historical records; this slice supersedes their
single-vertex Direct, viewport-drag and provisional-placement limits only within
the stated scope. No pixel or browser-render equivalence is claimed.

## Global Animate draw order — November 14, 2026

Installed 4.3.26 shows a Draw order Tree category with frontmost slots first,
a key button beside that category, Reset below the Tree, and discrete blue
Draw order → Default Dopesheet keys. Peachy follows that control hierarchy;
engine order remains back to front and setup slot identities stay fixed.
`=` / `-` moves the selected slot one place; Shift moves five, clamped at the
bounds. Auto Key off keeps both absent-time and existing-key edits pending.
Enabling Auto Key keys mixed pending edits together through the shared Session.

Actual native input verifies typed Rotate 15, pending Save exclusion, mixed
flush Undo/Redo, Shift clamping, boundary and Reset no-op redo, row drag with
one-step history, unselected source identity, Escape, held-pointer blocking,
outside release cancellation and full-width row re-entry. Exact global keys
support native keyboard copy/paste, reset-key retime to 1.75 seconds and Delete
with Undo/Redo. The exact final eight-key public example reopens in a fresh
process with four images and working playback. Both authored runtime checks and
installed 4.3.26 interchange pass. See [the review gallery](evidence/draw-order-authoring.html)
and [the measured contract](slices/draw-order-authoring.md).

Peachy restores pending work on mixed-flush Undo; the measured native reference
instead re-evaluates its keyed pose. Cross-layout clipboard mapping, draw-order
folders, Setup slot reordering, exact styling and the reference's compact
Tree/property sizing remain open. This is bounded control and interaction
parity, not pixel equivalence. Curves footer buttons now fit their column so
the plot keeps a stable width during a drag.

## Curves and scalar Graph — November 14, 2026

Installed 4.3.26 places Curves between viewport and Tree, above the full-width
Graph/Dopesheet dock. Peachy now follows that layout in Animate, with normalized
relative handles, a colored primary and gray secondary curves, Match/Separate,
and fitted finite Y controls. The fit freezes during a drag. Flat intervals leave
the plot blank while retaining raw excursions. Scalar Graph shares exact typed
selection and adds actual-value numeric/tangent editing through the same engine
actions and preview controller used by Deform and RGBA Graph.

Actual native input verifies drag/history, held and numeric Escape, repeated
Bezier reset, single-/multiple-final behavior, typed 6.5 handles and pending
rotation 13.5. Save excludes the pose; fresh-process exact recovery, all images
and playback pass. See [before/after review](evidence/curves-authoring.html) and
[the measured scope](slices/curves-authoring.md). Preset management remains
disabled; Last chosen, grouped native properties and several coupled domains
remain open. This is layout/interaction evidence, not pixel equivalence.

The current inventory is 16 of the installed editor's 17 views. Problems is still
missing; broader Color semantics and arbitrary docking remain.

## Slot attachment and RGBA authoring — November 14, 2026

Installed 4.3.26 observations put attachment keys beside the slot row and color
keys beside its Properties swatch. Properties opens Set slot color: vertical
alpha, SV square, hue strip, HSB/RGBA/hex fields and explicit OK/Cancel. Native
Dopesheet labels are Attach and RGBA; grouped RGBA curves show R/G/B/A values in
percent. Peachy now follows those controls with independent drawings and math,
neutral Attach markers and pink RGBA markers.

Actual native input verifies integer Alpha entry (128.9 becomes 128), full Cancel
rollback, pending Save exclusion, mixed-property K in one undo step, R tangent
editing at 80%, keyboard clipboard/Delete, numeric/held Escape cancellation and
fresh-process persistence/playback. Native exact-key labels use short frame
presentation while retaining exact f32 identities. See the
[before/after and controls gallery](evidence/slot-authoring.html).

Remaining differences include full Color-view Setup targets, separate RGB/alpha,
all-owner curves, exact styling, arbitrary docking and native
sub-byte precision/half-byte sampling ties. Numeric native calibration is a
separate gate from visual placement; neither establishes pixel equivalence.
Bounded all-owner Dopesheet rows have the separate ordinary-move acceptance above.

## Deform timeline comparison — November 14, 2026

Matched 1500×960 client-area captures from an owned installed Spine 4.3.26 window
show blue `Deform: <attachment>` rows under bones, full-width bottom
Graph/Dopesheet tabs beneath the Tree, and cyan 0–100 transitions resetting at
each key on a frame-based Graph axis. The continuing implementation follows
those observations through shared typed keys, clipboard operations and curve
commands. Native verification is recorded in [the slice](slices/deform-timeline.md).
Actual native acceptance passes key retiming, tangent drag, numeric percentage
entry, keyboard clipboard/delete, atomic history, Escape cancellation, playback
and fresh-process persistence. See the [review gallery](evidence/deform-timeline.html).
Reference captures remain private; committed screenshots use only Peachy and
original Peach Bot art.

The actual Views menu has 17 entries. At this Deform checkpoint Peachy implemented
15; Curves is now covered above. Problems is missing, and Slot Color does not yet establish current Color-view
behavior. This supersedes older claims of a complete 15-view reference inventory.
See [the current update audit](slices/spine-blog-audit-20261114.md).


## Animate mesh vertices — November 14, 2026

The public [mesh transform tools reference](https://esotericsoftware.com/spine-meshes#Transform-tools)
separates Setup vertex movement from Animate deform keys. Vertices now stays
in the current mode. In Animate, dragging or arrow-nudging one weighted or
unweighted vertex changes its deform pose. Existing Auto Key and K controls
apply; attachment properties show a colored Deform key and Delete key control.
World position is read-only. Setup soft-selection controls are disabled in Animate.
Escape/history/context cancellation follows the established gesture lifecycle.
See [the exact scope](slices/deform-authoring.md).

Remaining differences: explicit Vertices entry and contextual key/delete placement
are provisional. Transform-tool vertex selection, multiple vertices, rotation/scale,
Animate soft selection remain; Deform timeline/Graph is covered above. The installed
reference opened, but its exact mesh interaction was not established; the public
guide is the behavioral reference. Runtime agreement is a separate gate.

Chris's November 5 requirement is to reproduce Spine's visual layout, controls,
terminology and interaction conventions so a Spine user can use familiar habits.
UI parity is an acceptance criterion for every vertical slice. Match the reference
before adding a different arrangement or shortcut. Retain Peachy Animator's own
identity and independently written implementation and icons.

The behavioral reference is the installed Spine Editor 4.3.26, using our original
Peach Bot export imported into a disposable `.spine` project. Public references:
[UI guide](https://esotericsoftware.com/spine-ui),
[Views guide](https://esotericsoftware.com/spine-views),
[Tools guide](https://en.esotericsoftware.com/spine-tools/), and
[default shortcuts](https://esotericsoftware.com/spine-cheat-sheet).
The baseline is the documented default workspace; user layouts/hotkeys can differ.

## First alignment pass

| Reference convention | Current alignment |
| --- | --- |
| Menu and file/history shortcuts at top left | Compact Peachy menu, Open/Save/Undo/Redo; export in menu and Cmd/Ctrl+E |
| Views selector at top right | 16 bounded implemented views, close/reopen, workspace restore and F9; installed 4.3.26 has 17 views, with Problems still missing |
| Viewport left, Tree right | Right-side Tree; item properties below it; resizable panes |
| Setup/Animate at viewport's upper left | Mode switch there; Dopesheet appears in Animate |
| Main transform tools below viewport | Rotate/Translate selectors; numeric rotation, translation and scale |
| Animation views below viewport | Frame-based Graph/Dopesheet tabs across the bottom beneath the Tree; exact styling and arbitrary docking remain |
| Dense neutral dark UI, orange emphasis | Initial independent styling; detailed metrics/icons remain to align |
| C / V / X tools | Rotate / Translate / Scale; right-click switches the last two tools, right-drag pans |
| D playback; R / F frames | Forward play/stop, next/previous frame; Shift advances ten frames |
| Space / Escape selection | Deselect; Escape first cancels an active mesh drag |
| L / Cmd/Ctrl+L keying | Active supported transform / all supported transforms for selected bone |
| Cmd/Ctrl+R looping | Toggle loop without also stepping a frame |
| Arrows nudge | Active transform in the selected axes; Shift fine steps; explicit setup mesh vertices |

This removes the prototype's conflicting R-to-rotate, F-to-fit, Space-to-play,
arrow-to-step and custom M-to-mesh bindings. Fixed-UV setup vertices remain in
attachment properties. Interpolation labels are Linear, Stepped and Bezier.

## Remaining required work

- Align detailed spacing, fonts, control sizing, tool glyphs and visual states using
  Setup/Animate reference screenshots at matched viewport sizes.
- Extend the typed Tree with multi/range selection, creation and remaining rename
  workflows and drag/drop parenting/draw order. Introduce stable IDs before deletion
  or reparenting. Exact glyphs, spacing and every Tree preference remain to align.
- Complete main tool organization with Shear/Pose/Create, full Weights editing and compensation.
  Rotate/Translate/Scale and the axis selectors now cover the supported transform subset.
- Add movable tabs, arbitrary docking and saved workspace state. Graph/Dopesheet
  share bottom tabs with resizers and visibility controls.
- Add multiple/box selection outside the accepted one-mesh/one-bone Direct
  workflow and complete view-dependent input focus/navigation preferences.
  Extend Auto Key/unkeyed editing to new keyable types
  as their model and adapters are implemented.
- Match Dopesheet key selection, dragging, clipboard, pan/zoom and selection tools.
- Implement Edit Mesh UV/topology controls with their own reference semantics.
  Fixed-UV setup deformation must retain its distinct behavior.

## Verification gate

Observe the installed-editor interaction or record its public behavior reference,
implement through the shared core, then check the running native application's
placement and real mouse/key behavior. Verify mode changes, selection, gestures,
keying and undo with an original fixture. Record remaining differences here.
Export/runtime checks establish separate data compatibility, not UI parity.

Local reference captures stay outside Git. Repository screenshots contain our own
application and original artwork. No proprietary implementation or UI assets are
extracted or copied into the project.

## Tree and selection slice

The Tree now distinguishes skeleton, bones, slots, skin placeholders, attachments,
skins and animations. Names select their own properties. A skin/animation's visibility
dot activates it separately, following the public
[Tree](https://en.esotericsoftware.com/spine-tree),
[Skins view](https://esotericsoftware.com/spine-skins-view), and
[Animations view](https://en.esotericsoftware.com/spine-animations-view) behavior.
Named skin placeholders show the active attachment; default attachments remain
available through fallback. Show all skin attachments exposes inactive appearances
for inspection, with editing blocked until their skin is active.

Search retains ancestors and reveals matches through collapsed branches. Type filters
include quick Bones/Slots/Attachments views. Slots without bones are projected in
draw order. Attachment-filtered viewport picking selects a slot; a selected slot has
no implicit bone transform target. Branch arrows toggle a node, right-click toggles
its descendants, and expand/collapse-all controls are available.

Bone/slot visibility dots are temporary editor state. Setup attachment dots change
which placeholder the slot shows and are undoable document edits. That distinction
follows the [slots guide](https://en.esotericsoftware.com/spine-slots/) and
[keying guide](https://en.esotericsoftware.com/spine-keys). Attachment timelines in
Animate remain unsupported; these controls do not silently change the setup pose.
On macOS, the app's own standard Hide menu relinquishes Cmd+H so Show All can receive
it; the menu action remains available. No other application's menu is changed.

Setup region transforms, bone length and slot setup attachment use shared commands.
The transform toolbar acts only on the selected bone or an editable setup region.
Mesh vertex controls require selecting the mesh itself. Pointer gestures commit as
one history entry and Escape cancels them. Viewport picking uses triangles in reverse
slot order; transparent pixels are not sampled. Pixel-aware picking, mesh-wide
transforms, multi-selection and full Tree parity remain future work.

## Unkeyed pose and Auto Key slice

The main transform toolbar has **Auto Key** and **Key Edited**; **K** keys edited
properties across all bones, including unselected ones. This is called `Key Edited`
in the current [keying guide](https://esotericsoftware.com/spine-keys). Each supported
transform group has a green (absent), orange (edited), or red (keyed) key button.
Bones with pending edits have an orange Tree key button that keys only that bone.
**L**, **Cmd/Ctrl+L**, and explicit transform buttons key regardless of Auto Key.
Translation and scale key both axes by default; the underlying scalar model and
imported timelines remain intact. Separate-axis authoring preferences remain pending.

With Auto Key off, numeric/canvas/arrow edits change a transient multi-bone pose,
never setup data or animation keys. Gestures still have one-step undo and cancellation.
Moving the timeline clears pending edits; with no redo branch, Undo recovers their
absolute local values at the new frame. Starting playback also clears them. Switching
animation or Setup/Animate clears transient pose history to avoid stale edits crossing
contexts. Save/export exclude pending values; the status bar and close/open discard
dialog distinguish them from saved keys. Toggling Auto Key alone does not key a pose.

This completes bone transform keying for the current supported subset. Slot/deform/
constraint keying, fractional-frame authoring, complete Dopesheet behavior and exact
matched-size reference screenshots remain future parity gates.

## Transform tools and axes slice

The main toolbar now has Rotate (C), Translate (V), Scale (X), and the adjacent
vertical Local/Parent/World axis selectors. Translate and Scale draw independently
implemented red X / green Y handles; the drag target is captured at pointer press.
Scale handles always use local axes, including reflected scale. Parent/local/world
numeric conversion and gesture geometry live in the engine. World scale is displayed
for inspection; focused entry and numeric dragging use local scale, as documented by
Spine. World rotation entry specifies a direction while local animation rotation can
retain full turns. A zero-scale parent blocks inverse world translation/rotation.

Numeric entry commits on Enter/Tab and supports +value, +-value, *factor and /divisor.
Arrow keys now edit the active transform; Shift reduces the step. This corrects the
prototype's translation-only arrow behavior. Rotate gestures retain 15-degree Shift
snapping. Scale and axis edits use the existing Auto Key/unkeyed/undo paths.

The installed reference project opened as a task-owned on-screen Spine 4.3.26 window;
macOS refused its window screenshot. The public Tools toolbar and axes images were
visually inspected instead, and remain outside Git. Their layout places the transform
column next to the vertical axis selectors. Full matched-size visual comparison,
Shear/Pose/Create/Weights, compensation and all transform preferences remain pending.

## Selection history and groups slice

Page Up restores the previous selection and Page Down advances through selection
history. Deselecting is a remembered state; making a new selection branches history.
Cmd/Ctrl+0–9 stores a selection and 0–9 recalls it, following the public Tools guide.
Storing no selection clears that number. These are single-item groups until multiple
selection is implemented. Groups/history belong to the current editor session and
reset on opening a different document; persistent group/workspace preferences remain
pending.

History and groups retain typed items: recalling a slot cannot edit a bone; recalling
a skin inspects it without activating it. Invalid items are pruned after document
history changes. Recalled items use the same Tree reveal, properties and viewport
selection path as ordinary selection. Document undo never navigates selection.
Text fields retain digit input. Clicking a transform number stops playback before
entry; idle playback frames do not allocate numeric-edit state.

## Animation transport slice

A plays backward/stops and D plays forward/stops. Pressing the other direction while
playing switches direction. Independently drawn reverse/forward buttons use the same
transition. Looping wraps in either direction, including reversing from frame zero.

W/S navigate the nearest next/previous distinct key in the active animation's supported
tracks, and stop playback. Q goes to zero; E goes to the actual last key.
Key navigation uses the same
unkeyed-pose discard/recovery path as ordinary timeline movement. Selection and document
data do not change. Text-entry focus retains priority over these shortcuts.

Playback remains bounded to the native clip duration when Loop is off. Spine can play
outside the keyed range; that behavior, loop ranges, playback preferences, selected/
filtered timeline navigation policies and multiple active skeletons remain pending.
Current key navigation searches all supported bone tracks of the active animation.

## Interface icon cues

The titlebar uses independently drawn folder, disk, backward-history and forward-
history icons, with named shortcut tooltips and disabled states. File-menu entries
reuse those icons; Export uses an outward arrow. Views has a divided-window icon
and dropdown corner cue. Every implemented Views menu entry has an icon; Tree and
Dopesheet reuse theirs in their headings. View visibility retains its checked state,
and Hide/Restore views changes both its symbol and label. See
[the iconography contract](ICONOGRAPHY.md) for the shared vocabulary and remaining
coverage. No proprietary UI image or font is bundled.

## Naming and Dopesheet authoring slices

Bone, slot and animation names use the Tree properties Rename action and a modal
name dialog. F2 and double-clicking a supported Tree name open the same dialog,
following the public [Tree guide](https://esotericsoftware.com/spine-tree).
Enter/OK confirms; Escape/Cancel discards the draft. Blank or duplicate names leave
the document and history unchanged and show the error in the dialog. Names can be
changed in either Setup or Animate without altering transform keys. Multi-item,
skin, placeholder and attachment renaming remain pending.

Animation properties provide Duplicate with an explicit new-name dialog. The copy
retains duration, keys and curves and becomes the inspected selection. The active
animation stays unchanged until explicitly activated. This activation policy is a
bounded implementation choice; exact installed-editor duplication focus/activation
behavior has not yet been established. Creation/deletion/folders and full animation
management remain incomplete.

Dopesheet clicks select exact source keys independently of playhead position.
Cmd/Ctrl-click toggles keys; Delete/Backspace requires focus in the visible canvas.
Double-click deletes the clicked key. The toolbar offers the same deletion command
with an independent icon. Rotation/translation/scale keys use narrow green/blue/red
bars, following the public row images. The original single-bone scope is extended
by bounded all-owner represented rows and ordinary mixed-key movement, with
bounded native two-bone acceptance. Full overview/group selection, box selection,
Lock/Sync, general Tree multi-selection and Graph synchronization remain pending.
Jump-to-key is on;
configurable selection/scrubbing preferences remain pending.


## Key retiming and clipboard slice

Drag a selected key to move its selected group. An unselected key starts a new
single-key group when dragged. The pressed key's destination snaps to frame time;
other keys retain their relative offsets. Shift disables snapping. Cmd/Ctrl+Shift
captured at press duplicates the group. Source times remain exact, including
fractional keys closer than the usual keying tolerance. Ordinary clicks do not
snap an existing fractional key. Dragging preserves the playhead; a click jumps
to the clicked key. Negative destinations are clamped at the earliest source key.

A preview replaces exact destination collisions. Moving away restores those keys
from the transaction baseline; Escape or context/save/export/focus changes cancel
it. Release commits one undo step. This is bounded scalar-track retiming, informed
by the public [Dopesheet guide](https://esotericsoftware.com/spine-dopesheet#Moving-keys)
and [Keys guide](https://esotericsoftware.com/spine-keys). Timeline zoom/pan,
auto-pan, persistent selection boxes/scaling and full gesture preferences remain
pending. Duration now follows the highest key, including shrinkage when the last
key moves earlier; the display range remains separate.

Copy/Cut/Paste icons have the same session actions as focused Cmd/Ctrl+C/X/V.
Copy stores committed selected keys with relative times, scalar values and curves;
Paste uses the current bone/playhead. Cut deletes as one command before replacing
the clipboard. The buffer survives bone/animation changes and clears on opening a
project. Pending unkeyed poses remain separate and are called out in status text.
Undo/Redo clears key selection to avoid selecting restored collision destinations
by stale time identity.

Explicit Copy/Cut also writes a versioned text envelope to the system clipboard.
Keyboard Paste accepts only this session's unchanged envelope; arbitrary external
text and another application's clipboard edits cannot paste a stale internal buffer.
The toolbar Paste uses the internal buffer. Cross-project/system import and full
Spine clipboard format interoperability remain pending. Text fields, modal dialogs,
hidden views and Setup retain their own shortcut behavior. Interpolation controls
resolve the exact playhead key before considering a unique near match, and refuse
ambiguous near matches.


## Selection expansion and row controls

With Dopesheet focus, Cmd/Ctrl+A expands an existing selection to all keys in its
selected property rows, then to every shown key. With no keys selected it selects
all shown keys immediately. Further presses keep that selection. A held chord does
not advance phases. Manual selection, replacement, context changes and stale-key
pruning reset progression; ordinary frame reconciliation does not. Singleton rows
still consume the first phase even when their selected-key count stays unchanged.
Keys remain scoped to the current bone/animation; no hidden bone keys are included.

This follows the public [selection guide](https://esotericsoftware.com/spine-dopesheet#Selection)
and [official clarification](https://esotericsoftware.com/forum/d/17539-select-bones-keyframes-in-timeline-hotkey).
The selected-row union for a multi-row selection is a conservative implementation
choice pending installed-editor comparison. Overview/all-bone rows remain pending.

Selection and Copy/Cut/Paste/Delete share an ordered focused input stream. Delete
before Select All removes only the earlier selection; the reverse deletes expanded
keys. Text fields, modal dialogs and hidden/Setup views retain their inputs. Plain A
retains backward playback. Releases outside the Dopesheet still reset the held-key
latch. Active previews cancel to their prepress selection before expansion, retaining
the document, unkeyed pose and redo branch. Global history shortcuts remain outside
this stream: same-frame Undo followed by Select All currently leaves selection
empty, a known selection-order gap for a future unified shortcut dispatcher.

Clicking Rotation chooses Rotate, X/Y choose Translate and Scale X/Y choose Scale.
Row labels expose named button roles, shortcut hints and a hover cue. The label
column owns its input separately from the key grid, so label clicks cannot start
scrubbing or retiming. Right-click behavior is unchanged. A permanent single-line
footer keeps row geometry stable when selection changes.


## Animation end and authoring range

The frame counter shows cursor / highest keyed frame. An empty clip or keys only
at frame zero end at zero. The Dopesheet still displays at least one second and
includes the cursor, so it remains usable without reserve keys. This is a bounded
view policy until proper timeline pan/zoom, not a claim of exact Spine zoom behavior.
Keys and the playhead use the positive display extent; retiming freezes that extent
for the gesture even while the animation end changes.

Seeking, frame stepping and unkeyed posing can pass the last key without adding
keys. Keying there extends the animation; moving/deleting the last key shrinks it.
Undo/Redo and cancellation restore keys and therefore the end. The cursor remains
where the artist put it. A frame-zero key can be dragged into positive time.

For zero-length clips, current playback safely stops at zero in either direction,
including Loop. Nonlooping playback remains bounded to the last key. Exact Spine
empty-playback behavior and extended nonlooping transport remain comparison gates;
the installed-editor data round trip establishes file semantics, not those UI rules.

## Weighted inspection slice — November 6, 2026 UTC

Weighted mesh data now reaches the existing renderer and picking/bounds path.
Select the weighted attachment, choose **Vertices**, then click a numbered handle
or use **Vertex** to inspect its bone influences. Each stored entry is shown with
its bone name and a percentage; repeated and zero entries stay separate. Display
rounding does not change stored values. This is an inspection extension to the
existing properties panel, not an implemented Spine Weights view or Weights tool.

Inspection stops playback but preserves Setup/Animate, the current frame and an
unkeyed pose. Handles follow the posed world geometry in Animate. Weighted handle
drags and arrow nudges have no editing effect; local-coordinate fields are absent,
and subdivision is disabled. The same operations are rejected by the shared engine.
Returning to bone tools restores the normal pose/key/history paths. Native save
retains native v4 influences and excludes an unkeyed pose as before.

The properties scroll area retains its requested pane height as content changes.
Short initial bone properties no longer collapse the pane before a longer influence
list is selected. Native
verification exercised posed inspection, edit guards, restored bone tools, keying,
Undo/Redo and two save backups, then unweighted drag/subdivision. The working document
and original clipboard were restored. See [acceptance](evidence/weighted-native.json),
[weighted inspection](weighted-editor.png), and
[unweighted regression](weighted-unweighted-regression.png).

Bind/Unbind, Direct/brush editing, normalized weight changes, locks, Update bindings,
pies/overlay, weighted vertex transforms and full Weights-view layout remain pending.
Their shortcuts, selection state and Setup/Animate conventions need dedicated
acceptance. Runtime coordinate agreement does not establish that UI parity.

## Initial Bind and Weights view — November 6, 2026 UTC

This extends the inspection-only slice above. G selects a genuine Weights tool and
opens a named resizable Weights view; the Views menu and heading share its independent
vector icon. F9 hide/restore includes the view. G after hiding restores the saved
workspace and opens Weights. The right-column placement is provisional: public
control references do not establish the installed editor's exact default dock, and
movable tabs/arbitrary docking remain pending.

The view names the explicit mesh and binding bone. Bind supports mesh-first or
bone-first interaction with one selected target. No edit occurs on mode entry.
A concrete target click dispatches initial binding and ends the attempt; success
or failure never automatically retries. Space/Escape or Bind again exits without
rolling back completed work. Remove all is explicitly complete removal, rather
than implying that only the highlighted bone will be removed.

Mesh, vertex and bone inspection context survives normal transform-tool changes,
mode/animation changes and posing while the active appearance remains valid.
Normal bone edits still use the typed Tree selection. Binding mode itself cancels
on mode/animation changes, Undo/Redo, selection-history navigation, project open and view
hide/restore. Scrubbing can retain mode and captures the live pose on target click;
that policy is not claimed as observed Spine behavior. Inactive appearance or
slot-placeholder changes clear the context instead of redirecting a later edit.

G, Space/Escape and ordinary shortcuts respect text, menu and modal priority.
Weights focus admits C/V/X and Save/Undo. Genuine Weights participates in the last
two tools; temporary Mesh inspection preserves its independent return tracking.
The read-only bone list uses independent color cues shared by the viewport.
Weights percentages do not mutate or normalize imported influence entries.

The completed native run verifies G/C/right-click, retained vertex selection,
F9-to-G reopening, Setup Remove-all/Bind with zero observed current-shape error,
explicit weight-1 data, two verified Save backups plus Undo/Redo, pending Animate
locals/time with Remove-all, and Escape exit. It restores the working document/file
semantically at f32 precision and restores the original system clipboard; the raw
initial copy remains retained separately. See [native acceptance](evidence/binding-native.json)
and [the Weights view](binding-editor.png). Screenshot framing is not a claim of
pixel parity or exact Spine docking.

The functional run used `ca457f5`. The final explanatory-hint-only correction at
`a891007` passed the same 162 Rust tests and format/lint/build/architecture checks,
plus a separate focused native visual check,
with its document/file unchanged. The screenshot shows that final build. See
[final visual acceptance](evidence/binding-visual.json); it is separate from the
full functional run rather than a second full-run claim.

Direct/brush editing, additional bindings, Auto, Update, locks, weight clipboard,
multiple vertex/bone selection, pies/overlay and weighted vertex/topology editing
remain pending. No fake active controls advertise those features.

## Additional Bind and Direct controls — November 6, 2026 UTC

The existing Weights pane extends Bind to a genuinely new bone on an already
weighted mesh. A concrete target click appends that bone at 0% on every vertex;
already-bound bones fail explicitly and end the attempt without retry. Initial
Bind and Remove all keep their prior behavior. The pane retains its independent
icon/swatches and explicit mesh/vertex/bone context.

**Mode: Direct** is a static label for the sole implemented mode. **Weight** has a
percentage slider and numeric entry for one vertex and one existing bound bone.
The remaining positive weights share the remainder proportionally. Sparse or
repeated selected-vertex bindings show an unavailable reason. Imported percentages
are display-rounded without changing raw values merely on focus/Tab/blur; invalid
numeric text alone also leaves them and redo intact. Starting a Weight control
from a normal transform tool activates genuine Weights with coherent tool history.

A gesture freezes target, Setup/Animate mode, clip, actual time and one posed-local
snapshot. Each preview uses the same transaction baseline. Pointer release,
Enter/Tab or ordinary blur commits a valid change as one undo step after frame
actions and pointer-up. Escape, application focus loss, tool/mesh/vertex/bone/skin/
time/mode/clip changes, history, Open/Save/Export and view hide cancel first. Stale
numeric responses and held-pointer movement stay suppressed until release, so a
canceled weight cannot return on mouse-up. Undo/Redo during a preview cancels it
without consuming older history. Weight text retains text undo; owned-field
Cmd/Ctrl+S cancels then saves.

Edits preserve pending bone pose and create no keys. Time/context actions keep
their established pending-pose policy after canceling Direct. Changing weights
may deform a vertex; the UI does not compensate its bind position. The pane is
still provisionally docked in the right column. Exact installed-Spine placement,
vertical viewport weight dragging, multiple vertices/bones, brushes, Auto, locks,
Update, individual removal, pies/overlay and weight clipboard remain pending.

Core/CLI/runtime checks and headless input regressions do not establish native
pointer/text behavior or visual parity. The full native run at `694576a` separately
verifies scratch A=hand.R/B=forearm.R Bind/Add0 with zero observed current-shape
error, selected vertex 4's exact 30%/70% numeric result, Save and Undo/Redo, numeric
Escape and a real toolbar Save click, held-slider Escape/Cmd+S followed by further
movement/release without a ghost edit, and one-step slider history.

In Animate, Direct automatically activates genuine Weights from Rotate. The 45%
edit retains an unkeyed 13-degree rotation, exact pending locals/time and existing
keys; Save excludes that pending pose. The full run restores the working document
and file semantically at f32 precision and restores the original clipboard. Five
Save backups are verified, including the exact initial raw working copy.
See [native acceptance](evidence/direct-native.json).

[Visual review](evidence/direct-visual.json) of the same run verifies loaded
original artwork, independent Weights icon/bone colors and actual 30%/45% data and
controls. [Setup capture](direct-editor.png) and [posed capture](direct-posed.png)
show our editor only. This is neither a separate second full native run nor exact
installed-Spine docking, pixel-equivalence or full interaction-parity acceptance.


## Bone Shear and shared transform input — November 6, 2026 UTC

The fourth transform row provides bone-only **Shear [Z]**, local-policy X/Y entry
and paired keying. Its independent red X/green Y handles follow evaluated bone
axes. Toolbar and Dopesheet dimensions derive from the shared real editor style;
all seven rows and the footer are visible in the reviewed native Animate capture.
Region/slot selection cannot redirect Shear through a cached bone or Weights target.

Numeric and viewport gestures freeze the typed selection, authored locals/parent,
tool/axes, mode/clip/time and Auto Key. They share Session's fixed transaction
baseline and one history stack. Context/history/file actions cancel first; stale
blur and held-pointer input stay suppressed. Numeric text commits on Enter/Tab;
Escape or Save abandons uncommitted text. Tab-focused non-text buttons retain
global Undo/Redo/file shortcuts without stealing text undo or widget arrow input.

The final native run verifies typed Setup values, both handles, Undo/Redo, real Save
clicks and keys, held-pointer cancellation, pending Animate values, paired keying,
Auto Key and persistence. See [native evidence](evidence/shear-native.json),
[Setup capture](shear-editor.png), [posed capture](shear-posed.png), and
[visual review](evidence/shear-visual.json). The native-edited document also passes
packed runtime comparisons with pending rotation excluded from the export.

Exact installed-Spine handle shapes/signs/Shift behavior, empty-space mapping,
World/Parent Shear display and Local translation under explicit shear remain
comparison gates. The installed-editor checks are CLI data round trips. Fresh GUI
Screen Capture preflight was false; no proprietary UI screenshot or interactive
Shear comparison was obtained. Local labeling is a bounded policy rather than a
claim of observed exact display behavior.

## Normal IK Phase A — November 6, 2026 UTC

Constraints have a typed Tree folder and independently drawn cues on affected and
target bones. Setup properties follow the observed public guide: an IK Constraint
heading, linked Parent/Child/Target rows, a target pencil chooser, Positive in the
Options row and a numeric Mix field before its slider. Rename uses the existing
name dialog, F2 and double-click conventions. Selecting a linked target and pressing
V allows the usual viewport translation. Animate displays static settings read-only.

Native OS input verifies typed Mix, held slider cancellation, numeric Escape/Save,
Positive, Rename, chooser cancellation/retargeting and one-step history. Setup
rotation preserves authored winding on directly constrained bones (720 + 10 becomes
730); displayed solved motion does not overwrite authored values. Pending target
poses stay outside Save. Bind/Remove all captures the applied frame once, and
Direct weights retains the pending pose through Save and Undo/Redo.

Public guide image version is unknown and includes older controls. Its layout is
useful reference evidence, not proof of exact installed 4.3 UI parity. Our original
captures are `ik-editor.png`, `ik-posed.png` and `ik-weights.png`; proprietary guide
images are retained outside Git and are not application assets. Exact installed
interaction/visual comparison, partial-Mix World/Parent behavior, constraint
creation, animated settings and advanced controls remain gates. No fake creation
wizard or active unsupported option is shown. See `evidence/ik-visual.json` and the
[UI contract](slices/ik-ui.md).

## Views inventory and auxiliary panels — November 6, 2026 UTC

The selector previously listed only the three implemented views. The new
[Views audit](VIEWS.md) accounts for all 15 public-guide views and explains the
remaining eight disabled entries. Animations, Skins, Metrics and Outline now have
real panels using the existing document, Session and checked evaluated scene.
The right rail retains Tree and its contextual properties, with a resizable tabbed
auxiliary area. Menu entries open/focus views; close controls and F9 allow individual
and global dismissal. Weights shares these tabs without changing its command or
transaction boundaries. All view changes remain presentation state.

Animations click activates, right-click inspects its Tree item and double-click
uses Rename. Skins click activates one named skin, right-click inspects and Clear
skin restores default attachments. These panels intentionally omit unsupported
creation/folders and skin composition. Metrics uses actual stored/visible geometry
counts, plus explicitly named native scalar-track/key counts in Animate. Outline
renders the current pose without bone or selection overlays; pan/zoom are separate
from the main viewport and clicking centers that viewport. It is distinct from
Spine's independent Preview and does not implement playback mixing.

Rust egui interaction checks verify menu coverage and gates, typed selection versus
activation, unchanged document/history, close/reopen, F9/Weights restoration,
pending-pose preservation on Outline clicks and close controls at the minimum
window size. General tab docking, saved layouts, minimized icons, exact installed
4.3 per-mode lists and native visual equivalence remain comparison gates. Public
guides are live/unversioned; they do not establish exact installed pixel parity.


## Playback view — November 6, 2026

Animate's **Views → Playback** opens a real optional panel in the existing right
rail. Its independently drawn play/slider icon is shared by the menu, tab and
heading. Closing Dopesheet leaves the panel usable. Close/reopen, mode switches,
F9, Open and workspace restoration follow the other optional views.

The public [Playback guide](https://en.esotericsoftware.com/spine-playback)
places Timeline FPS before Speed and describes percentage shortcuts and a
session-only speed multiplier. Our panel follows that ordering, showing the
project's actual FPS read-only, a 1–200% slider and numeric percentage entry,
and 25/50/75/100/200% presets. Its additional transport shares direction, Loop,
frame/key navigation and cursor with Dopesheet and the existing shortcuts. The
multiplier changes elapsed playback time only; it is neither saved nor exported.
Changing speed preserves unkeyed poses and document history. Starting playback
or seeking continues to use Session's existing pending-pose policy.

FPS retiming, Stepped and Interpolated overrides remain explicit gaps. No
unsupported checkbox is presented as functional. The range, presets and right-rail
placement are local bounded choices. Exact installed 4.3 visual, range and
interaction comparison remains pending; the live public guide does not establish
pixel parity. Rust input checks cover actual typed percentage entry, independent
transport, workspace lifecycle and preserved document/pending-pose state. Native
acceptance and its limits are recorded in `evidence/playback.json`.


## Ghosting view — November 6, 2026

Animate's **Views → Ghosting** opens real onion-skin settings, with an independent
three-figure icon shared by the menu, tab and heading. Frames, Key Frames, Display
and Options follow the public [Ghosting guide](https://en.esotericsoftware.com/spine-ghosting).
The settings use collapsible sections in the existing right rail; primary controls
fit its default height at the minimum supported window size. The viewport's
**Ghosts** checkbox controls the same enabled state. Closing/minimizing settings
keeps the preview; Setup suppresses it, and Restore default workspace disables it.

Frames supports fractional reaches/steps and separate before/after colors. Key
Frames samples exact authored times rather than merging close keys. Current
shows committed animation at the live cursor so an unkeyed pose remains visible
for comparison. Images preserves texture detail; Solid uses independently derived
white alpha masks, with shared opacity. Anchor, On top, Loop, per-frame X/Y offsets
and a typed bone Selection filter with Lock/Refresh are working controls. Ghosts
reuse checked region, mesh, weighted and static IK evaluation. They are drawn
without changing picking, Fit, authoring selection, pending poses or undo history.

The engine bounds output to 64 samples and rejects invalid/over-budget requests.
A failed ghost layer leaves the current pose usable and displays its reason.
Native-f32 cursor values on an anchored sampling grid are recognized by exact
round-trip identity, avoiding a missing outer pose without an epsilon that merges
nearby authored times. Whole-number Key frame step and loop endpoint collision
policies are explicit bounded choices rather than claimed installed observations.

Motion Vectors, Silhouette/Xray outlines, multiple selected bones, persisted
preferences and exact installed-Spine visual/interaction comparison remain pending.
The public guide is live and unversioned. [Ghosting evidence](evidence/ghosting.json)
records engine/editor/native checks and the [native capture](ghosting-editor.png).
No proprietary images, icons or implementation were copied into the application.


## Compact Timeline view — November 6, 2026

**Views → Timeline** opens an optional compact panel below the viewport and main
transform toolbar. When both animation views are open, Timeline sits above
Dopesheet; closing Dopesheet leaves it usable. Its independent ruler/key/playhead
icon is shared by the menu and heading. Navigation uses independently drawn
triangles, bars and key diamonds with accessible names and shortcut tooltips.
The actual default editor style fits every control at the minimum window size.

The public [Timeline guide](https://en.esotericsoftware.com/spine-timeline) and
[Keys / Timeline guide](https://en.esotericsoftware.com/spine-keys#Timeline)
inform the compact placement, global key diamonds, last-key marker, cyan cursor,
mouse seeking, Shift subframes, wheel zoom, right-button pan and looping drag
convention. Current data and transport are shared with the existing editor.
Frame entry accepts decimals on Enter/Tab; Escape or clicking away cancels.
Rounded display-only focus/no-op and invalid text preserve exact cursor/pending
pose/history state. Pan, zoom and Zoom Keys remain presentation operations.

A fixed scrub map prevents playhead movement from resizing its input mapping.
Escape, context/file/history/view changes, focus loss and modal/error guards
cancel ownership. A cancelled held pointer waits for release. Text Undo stays
with text; Timeline-ruler focus enables transport shortcuts while key clipboard
and deletion remain restricted to Dopesheet focus. Seeking uses Session's existing
pose discard/recovery rules, with no second undo stack or new animation data.

The local ruler range is independent of Dopesheet, with a one-frame minimum span
and finite native-time bounds. Source key identities remain distinct even if
markers overlap on screen. Free docking, persisted preferences, shared pan/zoom,
per-animation Repeat and exact installed-editor comparison remain pending. The
existing nonlooping transport stops at the last key. The live guides are not a
versioned pixel reference. See [evidence](evidence/timeline-view.json) and the
[native capture](timeline-view-editor.png).


## Mesh Tools view — November 6, 2026

The public [Mesh Tools guide](https://en.esotericsoftware.com/spine-mesh-tools)
describes a soft-selection view ordered Size, Feather and Hull vertices. The
implementation follows that order in the same optional right-rail dock as other
auxiliary views. It is available in both modes, with an explicit Setup-only edit
scope. Opening it leaves the current mode, typed selection and pending pose alone.
Its Vertices button enters the existing attachment vertex workflow.

Size is a 0–1,000 world-pixel radius. Feather uses an independently implemented
linear outer falloff; Hull vertices can exclude unselected hull points. The one
explicitly selected point always moves, and Size zero affects only that point.
Viewport drag and arrow nudges use engine-generated atomic commands. A drag
freezes its baseline, influence weights and view scale, includes the release
position and forms one Undo step. Context/file/history/hide/focus actions cancel
before continuing and block the cancelled held pointer until release. Local X/Y
coordinate fields continue editing the explicitly chosen vertex only.

Cyan selection, blue falloff shading, gray unaffected points and the two radius
rings make the influence visible. Rings appear while hovering/adjusting Size or
Feather. Close/reopen and F9 retain preferences; Restore default workspace resets
them. Weighted meshes remain inspection-only and keep the Weights workflow.
Multiple selected points, Rotate/Scale soft transforms, weighted/Animate edits,
other attachment vertex types and deform keys are separate gaps. Linear falloff,
endpoint policy, slider limits and exact installed-editor interaction equivalence
have not been measured in installed Spine. Native input acceptance and rendering
evidence are reported separately in [Mesh Tools evidence](evidence/mesh-tools.json).


## Independent Preview — November 6, 2026

The public [Preview guide](https://en.esotericsoftware.com/spine-preview) describes
an animation display independent of the authoring viewport, useful during Setup,
with pan/zoom and per-track playback. **Views → Preview** now provides a compact
right-rail panel with separate animation/skin selectors, directional transport,
Start/End, Loop/Fit/Bones, decimal seconds, numeric percentage Speed and a seek
slider above its own image canvas. The four compact control rows leave at least
100 pixels for the image in the default dock at minimum window size; the initial taller layout
clipped it and was corrected before acceptance.

The view evaluates keyed regions, meshes and static IK without applying Session's
pending pose. Its clock and view changes preserve main authoring/selection/history.
Focus routes Preview transport keys locally and keeps main clipboard/Delete/nudge
actions out. Escape pauses and releases Preview focus. egui clears focus before
its shortcut pass on Escape, so the shell remembers the actual owner after all
panes render; this avoids accidentally clearing main selection. Hidden/inactive,
unfocused or modal Preview pauses. Setup remains supported; Open resets its
context while retaining Speed/Loop/Bones, with fresh numeric control IDs.

One track and instantaneous animation switches are explicit limits. Mixing,
multiple tracks, additive/alpha/hold-previous, follow-current and hide-controls are
pending. Current-clip Loop differs from next-entry Repeat. This is a functional
bounded Preview, not full installed-editor parity. The [evidence](evidence/preview-view.json)
separates egui interaction tests and actual native rendering from native-input
acceptance, which remains pending.


## Scalar Graph view — November 6, 2026

**Views → Graph** opens an Animate-only right-rail view for the selected typed
bone and one of seven supported transform properties. It draws an engine-sampled
value curve, exact key markers, frame/value ticks and the shared playhead. An
exact-key picker preserves access to coincident screen positions and close
native times; Fit and Zoom Keys adjust the presentation. Values are explicitly
native Setup offsets/multipliers. Missing tracks remain read-only.

Vertical marker drags change only an existing value, preserving its exact time
and outgoing curve, other keys and pending pose. Source context/map freeze;
release settles after all frame actions as one Undo step. Escape/context/file/
history/tool/hide/focus/modal actions cancel and block held-pointer re-entry.
Direct pose edits cancel the graph before applying a new pending value. Own canvas
focus suppresses main clipboard/Delete/transport/nudges; remembered actual focus
handles egui's pre-shortcut Escape blur without deselecting the main bone.

Rendering is bounded without changing document keys, and a virtualized picker
accesses every exact key. The finite clip height controls chart size in the
scrollable default dock; dense/selected-key details live in its tooltip. Main
pose-render errors do not block correction of finite scalar keys. Tangents,
retiming, key creation/clipboard, general mouse pan/zoom, multiple curves and exact
installed-editor equivalence remain pending. The [evidence](evidence/graph-view.json)
separates egui state checks and native rendering from native-input acceptance.


## Setup Slot Color — November 6, 2026

The public [Slot Color](https://en.esotericsoftware.com/spine-slot-color) and
[Slots](https://en.esotericsoftware.com/spine-slots) guides describe an inline
chooser for the selected slot or attachment's owning slot. The new view uses the
existing right dock, with a compact original saturation/value area, Hue/Alpha
strips, exact RGBA byte feedback and #RRGGBBAA text. Setup edits persist to native7;
Animate is explicitly read-only. Other typed selections never fall back to a
cached bone/slot. Scene tint reaches viewport, Outline and independent Preview;
ghost Images multiply slot RGBA, while Solid uses slot alpha with its own RGB.

Picker input freezes its context/Session baseline and settles after frame actions
as one Undo. Enter/Tab applies hex; invalid/no-op/focus-only/cancelled text keeps
raw RGBA/redo, including hidden RGB at alpha0. Hue-only gray/white choices retain
an intentional hue without creating document history. Cancellation, stale blur,
held-pointer blocking and end-frame Escape focus ownership follow the existing
view lifecycle. Existing pending poses remain outside these setup edits.

Nine chooser tests plus actual painted-mesh tint checks cover data/gesture/renderer
behavior. Native mouse/typed acceptance and exact installed-editor layout remain
separate gates. Color animation, dark/two-color tint, non-normal blending and free
docking are not presented as working. See [evidence](evidence/slot-color-view.json).


## WAV Audio view — November 6, 2026

**Views → Audio** provides a real bounded waveform/audition panel rather than a
disabled entry. Its Load WAV, independent transport/seek, Loop, Volume/Mute and
waveform zoom/pan use an immutable validated byte snapshot. Actual native player
time drives the cursor. macOS NSSound output is instance-owned and unnamed; it
never changes system gain or launches an external media player. Other platforms
retain waveform inspection and display the missing playback backend explicitly.

Source/player/preferences stay outside Document/history and main transport.
Failed replacement preserves the prior usable clip. Hide/inactive/focus/modal
pauses, explicit pause before synchronous dialogs, successful Open clearing,
new control epochs, held-pointer guards and actual end-frame focus ownership keep
independent input from changing the main rig. Default editors have no player;
normal Rust UI tests inject a mock and never initialize AppKit audio.

The official [Audio guide](https://en.esotericsoftware.com/spine-audio-view) centers
on keyed audio events. Those timelines, animation synchronization, Save/export,
other formats and full cross-platform playback are explicit future gaps. There is
no pretend device/rate/recording UI. [Evidence](evidence/audio-view.json) distinguishes
mock UI behavior, native silent-volume backend state, loaded native rendering and
pending full native mouse/keyboard acceptance. All 15 named views now have a
functional bounded scope; this is not complete installed-editor parity.


## Physics constraint properties — November 9, 2026

Implemented: physics constraints appear in the Tree's Constraints folder in
Spine's unified order with an original pendulum icon; selecting one shows
`Physics Constraint: name` with Bone, Translate X/Y, Rotate, Scale X, Shear X,
Scale Y mode, Limit, FPS, Inertia, Strength, Damping, Mass, Wind, Gravity and Mix,
each keyable setting with a Global checkbox, plus Rename. Animate shows the same
values read-only and lists this clip's physics keys.

Remaining differences: no viewport/toolbar physics controls (Simulate,
Deterministic, Reset, Reset All, Warm up), no simulation, no keying from
Properties, no Dopesheet physics rows, no constraint creation/deletion, and no
Tree warnings for invalid physics. Percent display for influences, Inertia,
Damping and Mix, and row order/grouping, are local choices not yet compared with
the installed editor's panel. Native OS input acceptance is pending.


## Bone Inherit checkboxes — November 9, 2026

Bone Properties add **Inherit: Rotation, Scale, Reflection** below Length,
editable in Setup (one undo step each) and read-only in Animate with a note when
the active mode is keyed. Reflection is enabled only with Rotation on and Scale
off. Row placement and the enabled/disabled rule are local choices pending a
comparison with the installed editor; keying inheritance is not offered yet.


## Transform constraint properties — November 9, 2026

Historical checkpoint; the November 15 X-to-Rotate continuation above adds
observed mapping controls, shared range edits and an owned numeric lifecycle.

Transform constraints appear in the Constraints folder with an original
follow icon. Properties show Source and constrained Bones as links and, for each
mapped property, Mix (percent, unbounded) and Offset; Setup edits apply once per
typed value or drag. Mode flags, mappings and keying are not editable yet;
layout is a local choice pending comparison with the installed editor.


## Path and clipping viewport guides — November 10, 2026

Observed installed Spine 4.3.26 with the original Path and Clip Labs: paths are
orange by default, selected paths show cyan knots/handles and end directions,
and clipping polygons use their nonessential editor colors with cyan selected
vertices. Both are selectable in the viewport and reveal the corresponding
Tree attachment/properties. The public [Paths](https://esotericsoftware.com/spine-paths)
and [Clipping](https://esotericsoftware.com/spine-clipping) guides distinguish
these vertices from image geometry and describe selection/transform workflows.

Implemented in the existing viewport, without adding a new view: cubic path
curves and closed clipping outlines, stored editor colors, selected cyan knots,
handles/vertices and dashed open-path end directions. Curve construction shares
the engine's knot interpretation. Guides use the evaluated pose, including
weighted vertices, deforms, active-skin fallback and keyed attachment visibility.
Hidden slots hide their guides; Fit includes guides, even without any images.
Outline clicks use the same typed Tree selection and filters as other picking.
Selecting these read-only attachments never exposes a cached bone as an edit target.

Native OS input on both original labs verifies outline/Tree selection, actual
typed search text, Space deselection, non-editing arrow input, slot-dot hide/show
and R frame stepping in Animate, while checking document/history remain unchanged.
The [gallery](evidence/attachment-overlays.html) includes full-size before/after
captures and identifies the separately verified interaction and runtime checks.

Remaining differences: no vertex dragging/edit mode, polygon fill, vertex
multi-selection, path/clipping transform controls or overlay preference panel.
Dash length, stroke widths and hover presentation are bounded local choices;
this is not pixel parity. Spine's CLI enables `convex` on the Clip Lab import,
so the original runtime-validated native polygon remains the geometry reference.
Installed-editor screenshots stay under `.local/overlays-20261110/`.


## Export consumer choice — November 14, 2026

The native Export action now opens an explicit Editor 4.3 / Runtime 4.3 chooser
before the directory panel. This is a consumer-safety control required by observed
name/placeholder import behavior, not a claim to match Spine's complete export
dialog layout. Each invocation defaults to Editor; Runtime retains independent
identities. Cancel/Escape and background input guards preserve pending edits and
history; a rejected Editor export creates no output. Actual native input and owned
Cocoa controls confirm the resulting export, plus preserved pending rotation and
redo. Native/MCP/CLI bundles match byte for byte. See the [review gallery](evidence/export-targets.html)
and [precise reference/acceptance contract](slices/export-targets.md). Broader
workspace, curve and current Color parity remain open in the blog audit.
