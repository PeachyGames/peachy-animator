//! Outside seeds choose an action-wide clip range without changing query policy.
use crate::*;
use peachy_document::*;

fn fixture() -> Document {
    let mut doc = Document::new("Original outside-seed Offset fixture".into(), 60).unwrap();
    for name in ["driver", "follower"] {
        doc.bones.push(Bone {
            name: name.into(),
            parent: Some(0),
            length: 60.,
            setup: Transform::default(),
            inherit: Inherit::Normal,
        });
    }
    let track = |bone, property, points: &[(f32, f32)]| Track {
        bone,
        property,
        keys: points
            .iter()
            .map(|&(time, value)| Keyframe {
                time,
                value,
                curve: Curve::Linear,
            })
            .collect(),
    };
    doc.animations.push(Animation::new(
        "outside",
        vec![
            track(
                1,
                Property::Y,
                &[
                    (0., 101.),
                    (0.25, 8.),
                    (0.5, 30.),
                    (0.95, -18.),
                    (1.25, 8.),
                    (1.5, 101.),
                ],
            ),
            track(
                2,
                Property::Rotation,
                &[
                    (0., -101.),
                    (0.25, 15.),
                    (0.65, -35.),
                    (1.05, 45.),
                    (1.25, 15.),
                    (2., -101.),
                ],
            ),
        ],
    ));
    doc.animations.push(Animation::new("untouched", vec![]));
    doc.validate().unwrap();
    doc
}
fn requested() -> CycleOffsetRange {
    CycleOffsetRange {
        start: 0.25,
        end: 1.25,
    }
}
fn global() -> CycleOffsetRange {
    CycleOffsetRange { start: 0., end: 2. }
}
fn seed(bone: usize, property: Property, time: f32) -> AnimationKey {
    AnimationKey::Bone {
        bone,
        property,
        time,
    }
}
fn driver(time: f32) -> AnimationKey {
    seed(1, Property::Y, time)
}
fn shown(doc: &Document) -> Vec<AnimationKey> {
    doc.animations[0]
        .tracks
        .iter()
        .flat_map(|track| {
            track
                .keys
                .iter()
                .map(move |key| seed(track.bone, track.property, key.time))
        })
        .collect()
}
fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.0001, "{actual} != {expected}");
}
fn points(actual: &Track, times: &[f32], values: &[f32]) {
    assert_eq!(actual.keys.len(), times.len());
    for ((key, &time), &value) in actual.keys.iter().zip(times).zip(values) {
        close(key.time, time);
        close(key.value, value);
    }
}
fn pending_pose(session: &mut Session) -> PoseEdits {
    let target = EditTarget::Animate {
        animation: 0,
        time: 0.5,
    };
    let mut local = session.authored_pose(target).unwrap().bone_locals()[0];
    local.x = 17.;
    session
        .edit_pose(0, target, local, &[Property::X], false)
        .unwrap();
    session.pose_edits().clone()
}

#[test]
fn cycle_offset_outside_native_mixed_seeds_use_one_global_action_range_but_queries_do_not() {
    let doc = fixture();
    let mut inner = Session::new(doc.clone()).unwrap();
    let all = shown(&doc);
    let generation = inner.document_generation();
    assert_eq!(
        inner
            .cycle_offset_selectable_keys(0, &all, requested())
            .unwrap(),
        all
    );
    assert!(inner.cycle_offset_memory().is_empty());
    assert_eq!(
        inner.cycle_offset_memory().effective_range(0, requested()),
        None
    );
    assert_eq!(inner.document_generation(), generation);
    assert_eq!(inner.document(), &doc);
    let receipt = inner
        .offset_animation_keys(0, &[driver(0.5)], requested(), 0.2)
        .unwrap();
    assert_eq!(receipt.phases[0].range, requested());
    assert_eq!(
        inner.document().animations[0].tracks[0].keys[0],
        doc.animations[0].tracks[0].keys[0]
    );
    assert_eq!(
        inner.document().animations[0].tracks[0].keys.last(),
        doc.animations[0].tracks[0].keys.last()
    );
    assert_eq!(
        inner.document().animations[0].tracks[1],
        doc.animations[0].tracks[1]
    );

    // Installed Spine 4.3.26: a genuine outside driver seed and an inside
    // follower seed together use the whole two-second clip for BOTH tracks.
    let mut session = Session::new(doc.clone()).unwrap();
    let sources = [driver(0.), seed(2, Property::Rotation, 0.65)];
    let receipt = session
        .offset_animation_keys(0, &sources, requested(), 0.2)
        .unwrap();
    assert_eq!(receipt.phases.len(), 2);
    assert!(receipt.phases.iter().all(|phase| phase.range == global()));
    assert_eq!(
        session
            .cycle_offset_memory()
            .effective_range(0, requested()),
        Some(global())
    );
    points(
        &session.document().animations[0].tracks[0],
        &[0.2, 0.45, 0.7, 1.15, 1.45, 1.7],
        &[101., 8., 30., -18., 8., 101.],
    );
    points(
        &session.document().animations[0].tracks[1],
        &[0., 0.2, 0.45, 0.85, 1.25, 1.45, 2.],
        &[-70.06666, -101., 15., -35., 45., 15., -70.06666],
    );
    assert_eq!(receipt.keys.len(), 13);
    assert_eq!(
        receipt.boundary_keys,
        [
            seed(2, Property::Rotation, 0.),
            seed(2, Property::Rotation, 2.)
        ]
    );
    assert_eq!(receipt.mappings.len(), 2);
    for (mapping, source) in receipt.mappings.iter().zip(&sources) {
        assert_eq!(&mapping.source, source);
    }
    close(receipt.mappings[0].target.as_ref().unwrap().time(), 0.2);
    close(receipt.mappings[1].target.as_ref().unwrap().time(), 0.85);
    assert_eq!(session.document().animations[1], doc.animations[1]);
}

#[test]
fn cycle_offset_outside_global_memory_keeps_boundary_lineage_raw_noops_and_preview_history() {
    let doc = fixture();
    let original_raw = serde_json::to_string(&doc).unwrap();
    let mut session = Session::new(doc.clone()).unwrap();
    let pending = pending_pose(&mut session);
    let first = session
        .offset_animation_keys(0, &[driver(0.)], requested(), 0.4)
        .unwrap();
    let inside = first.mappings[0].target.clone().unwrap();
    close(inside.time(), 0.4);
    assert!((requested().start..=requested().end).contains(&inside.time()));
    assert!(first.boundary_keys.is_empty());
    // The selected anchor is now inside the visible bounds, but its remembered
    // action still uses the full clip. The partial track's last authored key
    // landing at2 is genuine, and the generated held key at0 is not.
    let second = session
        .offset_animation_keys(0, &[inside], requested(), 0.1)
        .unwrap();
    assert_eq!(second.phases[0].range, global());
    assert_eq!(second.phases[0].phase, 0.5);
    points(
        &session.document().animations[0].tracks[0],
        &[0., 0.5, 0.75, 1., 1.45, 1.75, 2.],
        &[101., 101., 8., 30., -18., 8., 101.],
    );
    assert_eq!(
        session.document().animations[0].tracks[0].keys[0].curve,
        Curve::Stepped
    );
    let mask = session
        .cycle_offset_selectable_keys(0, &shown(session.document()), requested())
        .unwrap();
    assert!(!mask.contains(&driver(0.)));
    assert!(mask.contains(&driver(2.)));
    let active = second.mappings[0].target.clone().unwrap();
    let shifted = session.document().clone();
    let shifted_memory = session.cycle_offset_memory().clone();
    session
        .dispatch(Command::RenameAnimation {
            animation: 1,
            name: "redo witness".into(),
        })
        .unwrap();
    session.undo();
    let raw = serde_json::to_string(session.document()).unwrap();
    let generation = session.document_generation();
    for delta in [-2., 2.] {
        let receipt = session
            .offset_animation_keys(0, std::slice::from_ref(&active), requested(), delta)
            .unwrap();
        assert_eq!(serde_json::to_string(session.document()).unwrap(), raw);
        assert_eq!(session.cycle_offset_memory(), &shifted_memory);
        assert_eq!(session.document_generation(), generation);
        assert_eq!(session.pose_edits(), &pending);
        assert!(session.can_redo());
        assert_eq!(receipt.mappings[0].target.as_ref(), Some(&active));
    }
    // A binary quarter of the two-second period returns to the original raw
    // source, rather than preserving any generated boundary or Step curve.
    session
        .offset_animation_keys(0, std::slice::from_ref(&active), requested(), -0.5)
        .unwrap();
    assert_eq!(
        serde_json::to_string(session.document()).unwrap(),
        original_raw
    );
    assert_eq!(session.pose_edits(), &pending);
    session.undo();
    assert_eq!(session.document(), &shifted);
    assert_eq!(session.cycle_offset_memory(), &shifted_memory);
    session.redo();
    assert_eq!(
        serde_json::to_string(session.document()).unwrap(),
        original_raw
    );
    session.undo();
    assert!(session.can_redo());
    session.begin_transaction();
    session
        .preview_offset_animation_keys(0, std::slice::from_ref(&active), requested(), 0.125)
        .unwrap();
    let preview = session
        .preview_offset_animation_keys(0, std::slice::from_ref(&active), requested(), 0.25)
        .unwrap();
    assert_eq!(preview.phases[0].phase, 0.75);
    assert_eq!(preview.phases[0].range, global());
    session.cancel_transaction();
    assert_eq!(session.document(), &shifted);
    assert_eq!(session.cycle_offset_memory(), &shifted_memory);
    assert_eq!(session.pose_edits(), &pending);
    assert!(session.can_redo());
}

#[test]
fn cycle_offset_outside_ignores_known_inner_seams_before_global_recapture() {
    let doc = fixture();
    let mut session = Session::new(doc.clone()).unwrap();
    session
        .offset_animation_keys(0, &[driver(0.5)], requested(), 0.2)
        .unwrap();
    let mask = session
        .cycle_offset_selectable_keys(0, &shown(session.document()), requested())
        .unwrap();
    assert!(mask.contains(&driver(0.)));
    assert!(!mask.contains(&driver(0.25)));
    let sources = [driver(0.25), driver(0.)];
    let receipt = session
        .offset_animation_keys(0, &sources, requested(), 0.1)
        .unwrap();
    assert_eq!(receipt.phases.len(), 1);
    assert_eq!(receipt.phases[0].range, global());
    assert_eq!(receipt.phases[0].phase, 0.1);
    assert_eq!(receipt.mappings[0].source, sources[0]);
    assert_eq!(receipt.mappings[0].target, None);
    assert_eq!(receipt.mappings[1].source, sources[1]);
    close(receipt.mappings[1].target.as_ref().unwrap().time(), 0.1);
    assert_eq!(receipt.keys.len(), 7);
    assert!(receipt.boundary_keys.is_empty());
    points(
        &session.document().animations[0].tracks[0],
        &[0.1, 0.35, 0.55, 0.8, 1.25, 1.35, 1.6],
        &[101., -9.33333, 8., 30., -18., -9.33333, 101.],
    );
    assert_eq!(
        session.document().animations[0].tracks[1],
        doc.animations[0].tracks[1]
    );
}

#[test]
fn cycle_offset_outside_changed_unselected_clip_extent_is_stale_for_masks_and_frozen_plans() {
    let doc = fixture();
    let mut session = Session::new(doc).unwrap();
    let receipt = session
        .offset_animation_keys(0, &[driver(0.)], requested(), 0.4)
        .unwrap();
    let accepted = session.document().clone();
    let memory = session.cycle_offset_memory().clone();
    let generation = session.document_generation();
    let plan = CycleOffsetPlan::capture_with_memory(
        &accepted,
        0,
        std::slice::from_ref(receipt.mappings[0].target.as_ref().unwrap()),
        requested(),
        &memory,
    )
    .unwrap();
    let mut changed = accepted.clone();
    changed.animations[0].tracks[1]
        .keys
        .last_mut()
        .unwrap()
        .time = 2.25;
    changed.validate().unwrap();
    assert!(plan.advance(&changed, 0.).unwrap_err().contains("Stale"));
    assert!(
        cycle_offset_selectable_keys(&changed, 0, &shown(&changed), requested(), &memory)
            .unwrap_err()
            .contains("Stale")
    );
    assert_eq!(session.document(), &accepted);
    assert_eq!(session.cycle_offset_memory(), &memory);
    assert_eq!(session.document_generation(), generation);
}
