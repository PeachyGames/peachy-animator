use super::*;

fn fixture(root: &Path) -> Vec<u8> {
    use peachy_document::{
        Animation, Bone, Curve, Document, Inherit, Keyframe, Property, Track, Transform,
    };
    let mut document = Document::new("Original complete-track Offset lab".into(), 60).unwrap();
    for name in ["driver", "follower"] {
        document.bones.push(Bone {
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
    document.animations.push(Animation::new(
        "closed",
        vec![
            track(
                1,
                Property::Y,
                &[(0., 0.), (0.25, 10.), (0.5, -10.), (1., 0.)],
            ),
            track(
                2,
                Property::Rotation,
                &[(0., 5.), (0.25, 25.), (0.75, -5.), (1., 5.)],
            ),
            track(0, Property::Rotation, &[(0., 3.), (1., 9.)]),
        ],
    ));
    document
        .animations
        .push(Animation::new("untouched", vec![]));
    peachy_io::create_project(&root.join("offset.peachy"), &document).unwrap();
    fs::read(root.join("offset.peachy")).unwrap()
}

fn selection(document: &Value, bones: &[usize]) -> Value {
    let mut keys = Vec::new();
    for bone in bones {
        for track in document["animations"][0]["tracks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|track| track["bone"] == *bone)
        {
            for key in track["keys"].as_array().unwrap() {
                keys.push(json!({"type":"bone","bone":bone,"property":track["property"],"time":key["time"]}));
            }
        }
    }
    json!(keys)
}

async fn mutate(client: &RunningService<RoleClient, ()>, name: &str, mut args: Value) -> Value {
    args["expected_revision"] = doc(client).await["state"]["revision"].clone();
    success(call(client, name, args).await)
}

async fn offset(client: &RunningService<RoleClient, ()>, bones: &[usize], delta: f32) -> Value {
    let current = doc(client).await;
    mutate(client,"offset_animation_keys",json!({"animation":0,"keys":selection(&current["document"],bones),"range":{"start":0,"end":1},"delta":delta})).await
}

async fn rejected(client: &RunningService<RoleClient, ()>, tool: &str, args: Value) {
    let before = doc(client).await;
    let result = client
        .call_tool(
            CallToolRequestParams::new(tool.to_owned())
                .with_arguments(args.as_object().unwrap().clone()),
        )
        .await;
    assert!(
        result.is_err()
            || result
                .as_ref()
                .is_ok_and(|result| result.is_error == Some(true)),
        "Accepted {args}"
    );
    assert_eq!(
        doc(client).await,
        before,
        "Rejected request changed authoring state/revision/memory presence"
    );
}

fn phases(receipt: &Value) -> Vec<f64> {
    receipt["phases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|phase| phase["phase"].as_f64().unwrap())
        .collect()
}

fn assert_phases(receipt: &Value, expected: &[f64]) {
    let actual = phases(receipt);
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.into_iter().zip(expected) {
        assert!(
            (actual - expected).abs() < 0.0000001,
            "{actual} != {expected}"
        );
    }
}

#[tokio::test]
async fn stdio_cycle_offset_closed_inner_loop_preserves_outside_data_and_reopens() {
    use peachy_document::{Curve, Document, Keyframe};
    let root = Sandbox::new();
    let mut native =
        peachy_io::decode_project(std::str::from_utf8(&fixture(&root.0)).unwrap()).unwrap();
    native.animations[0].tracks[0].keys = [
        (0., 101.),
        (0.25, 8.),
        (0.5, 30.),
        (0.95, -18.),
        (1.25, 8.),
        (1.5, 101.),
    ]
    .into_iter()
    .map(|(time, value)| Keyframe {
        time,
        value,
        curve: Curve::Linear,
    })
    .collect();
    peachy_io::create_project(&root.0.join("inner.peachy"), &native).unwrap();
    let source = fs::read(root.0.join("inner.peachy")).unwrap();
    let client = start(&root.0).await;
    mutate(&client, "open_project", json!({"path":"inner.peachy"})).await;
    let baseline = doc(&client).await;
    let receipt = mutate(
        &client,
        "offset_animation_keys",
        json!({
            "animation":0,"keys":[{"type":"bone","bone":1,"property":"y","time":0.5}],
            "range":{"start":0.25,"end":1.25},"delta":0.2
        }),
    )
    .await;
    assert_phases(&receipt, &[0.2]);
    assert_eq!(receipt["keys"].as_array().unwrap().len(), 5);
    assert_eq!(receipt["boundaryKeys"][0]["time"], 0.25);
    assert_eq!(receipt["boundaryKeys"][1]["time"], 1.25);
    assert!(
        receipt["keys"]
            .as_array()
            .unwrap()
            .iter()
            .all(|key| { (0.25..=1.25).contains(&key["time"].as_f64().unwrap()) })
    );
    let changed = doc(&client).await;
    let actual = changed["document"]["animations"][0]["tracks"][0]["keys"]
        .as_array()
        .unwrap();
    assert_eq!(actual.len(), 7);
    for ((key, time), value) in actual
        .iter()
        .zip([0., 0.25, 0.45, 0.7, 1.15, 1.25, 1.5])
        .zip([101., -9.33333, 8., 30., -18., -9.33333, 101.])
    {
        assert!((key["time"].as_f64().unwrap() - time).abs() < 0.0001);
        assert!((key["value"].as_f64().unwrap() - value).abs() < 0.0001);
        assert_eq!(key["curve"], "linear");
    }
    let original = &baseline["document"]["animations"][0]["tracks"][0]["keys"];
    assert_eq!(actual.first().unwrap(), &original[0]);
    assert_eq!(actual.last().unwrap(), &original[5]);
    assert_eq!(
        changed["document"]["animations"][0]["tracks"][1],
        baseline["document"]["animations"][0]["tracks"][1]
    );
    assert_eq!(
        changed["document"]["animations"][0]["tracks"][2],
        baseline["document"]["animations"][0]["tracks"][2]
    );
    let outside = mutate(
        &client,
        "offset_animation_keys",
        json!({
            "animation":0,
            "keys":[{"type":"bone","bone":1,"property":"y","time":0}],
            "range":{"start":0.25,"end":1.25},"delta":0.2
        }),
    )
    .await;
    assert_eq!(outside["phases"][0]["range"], json!({"start":0.,"end":1.5}));
    mutate(&client, "history", json!({"action":"undo"})).await;
    assert_eq!(doc(&client).await["document"], changed["document"]);
    let resumed = mutate(
        &client,
        "offset_animation_keys",
        json!({
            "animation":0,"keys":[receipt["mappings"][0]["target"]],
            "range":{"start":0.25,"end":1.25},"delta":0
        }),
    )
    .await;
    assert_phases(&resumed, &[0.2]);
    assert_eq!(
        resumed["phases"][0]["range"],
        json!({"start":0.25,"end":1.25})
    );
    assert_eq!(doc(&client).await["document"], changed["document"]);
    mutate(&client, "history", json!({"action":"undo"})).await;
    let undone = doc(&client).await;
    assert_eq!(undone["document"], baseline["document"]);
    assert_eq!(undone["state"]["hasCycleOffsetMemory"], false);
    mutate(&client, "history", json!({"action":"redo"})).await;
    assert_eq!(doc(&client).await["document"], changed["document"]);
    mutate(&client, "save_project", json!({"directory":"inner-saved"})).await;
    let saved: Document = peachy_io::decode_project(
        &fs::read_to_string(root.0.join("inner-saved/project.peachy")).unwrap(),
    )
    .unwrap();
    let expected: Document = serde_json::from_value(changed["document"].clone()).unwrap();
    assert_eq!(saved, expected);
    mutate(
        &client,
        "open_project",
        json!({
            "path":"inner-saved/project.peachy","discard_changes":true
        }),
    )
    .await;
    let reopened = doc(&client).await;
    assert_eq!(reopened["document"], changed["document"]);
    for field in [
        "hasCycleOffsetMemory",
        "hasPendingEdits",
        "canUndo",
        "canRedo",
    ] {
        assert_eq!(reopened["state"][field], false);
    }
    assert_eq!(fs::read(root.0.join("inner.peachy")).unwrap(), source);
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn stdio_cycle_offset_nonlinear_transitions_and_mixed_outside_range_reopen() {
    use peachy_document::{Curve, Document, Keyframe};
    let root = Sandbox::new();
    let mut native =
        peachy_io::decode_project(std::str::from_utf8(&fixture(&root.0)).unwrap()).unwrap();
    let keys = |points: &[(f32, f32)]| {
        points
            .iter()
            .map(|&(time, value)| Keyframe {
                time,
                value,
                curve: Curve::Linear,
            })
            .collect()
    };
    native.animations[0].name = "nonlinear".into();
    native.animations[0].tracks[0].keys = keys(&[
        (0., 101.),
        (0.25, 8.),
        (0.5, 30.),
        (0.95, -18.),
        (1.25, 8.),
        (1.5, 101.),
    ]);
    native.animations[0].tracks[1].keys = keys(&[
        (0., -101.),
        (0.25, 15.),
        (0.65, -35.),
        (1.05, 45.),
        (1.25, 15.),
        (1.5, -101.),
    ]);
    let mut mixed = native.animations[0].clone();
    mixed.name = "mixed".into();
    mixed.tracks[1].keys.last_mut().unwrap().time = 2.;
    native.animations[1] = mixed;
    native.animations[0].tracks[0].keys[0].curve =
        Curve::Bezier([0.03 / 0.25, 29. / -93., 0.19 / 0.25, -121. / -93.]);
    native.animations[0].tracks[0].keys[4].curve =
        Curve::Bezier([0.05 / 0.25, 17. / 93., 0.2 / 0.25, 57. / 93.]);
    peachy_io::create_project(&root.0.join("transitions.peachy"), &native).unwrap();
    let source = fs::read(root.0.join("transitions.peachy")).unwrap();
    let client = start(&root.0).await;
    mutate(
        &client,
        "open_project",
        json!({"path":"transitions.peachy"}),
    )
    .await;
    let baseline = doc(&client).await;
    mutate(
        &client,
        "offset_animation_keys",
        json!({"animation":0,
        "keys":[{"type":"bone","bone":1,"property":"y","time":0.5}],
        "range":{"start":0.25,"end":1.25},"delta":0.2}),
    )
    .await;
    let inner = doc(&client).await;
    let driver = inner["document"]["animations"][0]["tracks"][0]["keys"]
        .as_array()
        .unwrap();
    let handles = driver[0]["curve"]["bezier"].as_array().unwrap();
    let left = driver[0]["value"].as_f64().unwrap();
    let span = driver[1]["value"].as_f64().unwrap() - left;
    for (actual, expected) in [
        0.25 * handles[0].as_f64().unwrap(),
        left + span * handles[1].as_f64().unwrap(),
        0.25 * handles[2].as_f64().unwrap(),
        left + span * handles[3].as_f64().unwrap(),
    ]
    .into_iter()
    .zip([0.03, 130., 1. / 6., -9.33333])
    {
        assert!((actual - expected).abs() < 0.0001, "{actual} != {expected}");
    }
    assert_eq!(
        driver.iter().find(|key| key["time"] == 1.25).unwrap()["curve"],
        "linear"
    );
    assert_eq!(
        inner["document"]["animations"][1],
        baseline["document"]["animations"][1]
    );
    mutate(&client, "history", json!({"action":"undo"})).await;
    assert_eq!(doc(&client).await["document"], baseline["document"]);
    let request = json!({"animation":1,
        "keys":[{"type":"bone","bone":1,"property":"y","time":0},
                {"type":"bone","bone":2,"property":"rotation","time":0.65}],
        "range":{"start":0.25,"end":1.25},"delta":0.2});
    let receipt = mutate(&client, "offset_animation_keys", request.clone()).await;
    assert_phases(&receipt, &[0.2, 0.2]);
    for phase in receipt["phases"].as_array().unwrap() {
        assert_eq!(phase["range"], json!({"start":0.,"end":2.}));
    }
    let changed = doc(&client).await;
    let assert_points = |actual: &Value, expected: &[(f64, f64)]| {
        let actual = actual.as_array().unwrap();
        assert_eq!(actual.len(), expected.len());
        for (key, &(time, value)) in actual.iter().zip(expected) {
            assert!((key["time"].as_f64().unwrap() - time).abs() < 0.0001);
            assert!((key["value"].as_f64().unwrap() - value).abs() < 0.0001);
            assert_eq!(key["curve"], "linear");
        }
    };
    assert_points(
        &changed["document"]["animations"][1]["tracks"][0]["keys"],
        &[
            (0.2, 101.),
            (0.45, 8.),
            (0.7, 30.),
            (1.15, -18.),
            (1.45, 8.),
            (1.7, 101.),
        ],
    );
    assert_points(
        &changed["document"]["animations"][1]["tracks"][1]["keys"],
        &[
            (0., -70.06666),
            (0.2, -101.),
            (0.45, 15.),
            (0.85, -35.),
            (1.25, 45.),
            (1.45, 15.),
            (2., -70.06666),
        ],
    );
    assert_eq!(
        changed["document"]["animations"][0],
        baseline["document"]["animations"][0]
    );
    assert_eq!(
        changed["document"]["animations"][1]["tracks"][2],
        baseline["document"]["animations"][1]["tracks"][2]
    );
    let mut stale = request;
    stale["expected_revision"] = baseline["state"]["revision"].clone();
    rejected(&client, "offset_animation_keys", stale).await;
    mutate(
        &client,
        "save_project",
        json!({"directory":"transitions-saved"}),
    )
    .await;
    let saved: Document = peachy_io::decode_project(
        &fs::read_to_string(root.0.join("transitions-saved/project.peachy")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        saved,
        serde_json::from_value::<Document>(changed["document"].clone()).unwrap()
    );
    mutate(
        &client,
        "open_project",
        json!({"path":"transitions-saved/project.peachy",
        "discard_changes":true}),
    )
    .await;
    let reopened = doc(&client).await;
    assert_eq!(reopened["document"], changed["document"]);
    for field in [
        "hasCycleOffsetMemory",
        "hasPendingEdits",
        "canUndo",
        "canRedo",
    ] {
        assert_eq!(reopened["state"][field], false);
    }
    assert_eq!(fs::read(root.0.join("transitions.peachy")).unwrap(), source);
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn stdio_cycle_offset_track_cohorts_reselection_pending_undo_and_reopen() {
    let root = Sandbox::new();
    let source = fixture(&root.0);
    let client = start(&root.0).await;
    let tools = client.list_tools(Default::default()).await.unwrap().tools;
    assert_eq!(tools.len(), 25);
    for name in ["offset_animation_keys", "reset_cycle_offset_memory"] {
        let tool = tools.iter().find(|tool| tool.name == name).unwrap();
        assert_eq!(tool.input_schema["additionalProperties"], false);
    }
    success(
        call(
            &client,
            "open_project",
            json!({"expected_revision":0,"path":"offset.peachy"}),
        )
        .await,
    );
    let baseline = doc(&client).await;
    assert_eq!(baseline["state"]["hasCycleOffsetMemory"], false);
    let transform =
        json!({"x":17.,"y":0.,"rotation":0.,"scale_x":1.,"scale_y":1.,"shear_x":0.,"shear_y":0.});
    mutate(
        &client,
        "edit_bone_poses",
        json!({"target":{"mode":"animate","animation":0,"time":0.5},
        "edits":[{"bone":0,"transform":transform,"properties":["x"]}],"auto_key":false}),
    )
    .await;
    let pending = doc(&client).await;
    let first = offset(&client, &[1], 0.1).await;
    assert_phases(&first, &[0.1]);
    assert_eq!(first["boundaryKeys"].as_array().unwrap().len(), 2);
    assert_eq!(first["state"]["hasCycleOffsetMemory"], true);
    let mappings = first["mappings"].as_array().unwrap();
    let requested = selection(&pending["document"], &[1]);
    assert_eq!(mappings.len(), requested.as_array().unwrap().len());
    for (mapping, source) in mappings.iter().zip(requested.as_array().unwrap()) {
        assert_eq!(&mapping["source"], source);
        assert!(
            first["keys"]
                .as_array()
                .unwrap()
                .contains(&mapping["target"])
        );
    }
    assert_eq!(
        mappings.first().unwrap()["target"],
        mappings.last().unwrap()["target"],
        "Distinct start/end sources share one wrapped point"
    );
    let first_state = doc(&client).await;
    assert_eq!(
        first_state["state"]["pendingPose"],
        pending["state"]["pendingPose"]
    );
    mutate(&client, "history", json!({"action":"undo"})).await;
    let undone = doc(&client).await;
    assert_eq!(undone["document"], baseline["document"]);
    assert_eq!(undone["state"]["hasCycleOffsetMemory"], false);
    assert_eq!(
        undone["state"]["pendingPose"],
        pending["state"]["pendingPose"]
    );
    mutate(&client, "history", json!({"action":"redo"})).await;
    assert_eq!(doc(&client).await["document"], first_state["document"]);
    // Native Driver+6 then both+6 changes the affected track cohort. Recapture
    // the CURRENT driver curve, retaining its prior seam as ordinary source data.
    let both = offset(&client, &[1, 2], 0.1).await;
    assert_phases(&both, &[0.1, 0.1]);
    let changed = doc(&client).await;
    assert_eq!(
        changed["document"]["animations"][0]["tracks"][0]["keys"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert_eq!(
        changed["document"]["animations"][0]["tracks"][1]["keys"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    assert_eq!(
        first_state["document"]["animations"][0]["tracks"][1],
        baseline["document"]["animations"][0]["tracks"][1]
    );
    // Different seed count/order within the SAME cohort must preserve origins.
    let all_reversed = selection(&changed["document"], &[2, 1]);
    let seeds = all_reversed.as_array().unwrap();
    let one_per_track = json!([
        seeds
            .iter()
            .find(|key| key["bone"] == 2
                && key["time"].as_f64().unwrap() > 0.
                && key["time"].as_f64().unwrap() < 1.)
            .unwrap(),
        seeds
            .iter()
            .find(|key| key["bone"] == 1
                && key["time"].as_f64().unwrap() > 0.
                && key["time"].as_f64().unwrap() < 1.)
            .unwrap()
    ]);
    let reselected = mutate(
        &client,
        "offset_animation_keys",
        json!({"animation":0,"keys":one_per_track,
        "range":{"start":0,"end":1},"delta":0}),
    )
    .await;
    assert_phases(&reselected, &[0.1, 0.1]);
    assert_eq!(doc(&client).await["document"], changed["document"]);
    let continued = offset(&client, &[2, 1], 0.1).await;
    assert_phases(&continued, &[0.2, 0.2]);
    assert_eq!(continued["phases"][0]["source"]["bone"], 2);
    assert_eq!(continued["phases"][1]["source"]["bone"], 1);
    assert_eq!(
        continued["phases"][0]["range"],
        json!({"start":0.,"end":1.})
    );
    let final_state = doc(&client).await;
    assert_eq!(
        final_state["document"]["animations"][1],
        baseline["document"]["animations"][1]
    );
    assert_eq!(
        final_state["document"]["animations"][0]["tracks"][2],
        baseline["document"]["animations"][0]["tracks"][2]
    );
    assert_eq!(
        final_state["state"]["pendingPose"],
        pending["state"]["pendingPose"]
    );
    for (track, maximum) in final_state["document"]["animations"][0]["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .take(2)
        .zip([6, 5])
    {
        assert!(
            track["keys"].as_array().unwrap().len() <= maximum,
            "Repeated edits within one cohort accumulated new seam keys"
        );
    }
    mutate(&client, "save_project", json!({"directory":"offset-saved"})).await;
    let saved = doc(&client).await;
    assert_eq!(saved["state"]["hasCycleOffsetMemory"], true);
    assert_eq!(
        saved["state"]["pendingPose"],
        pending["state"]["pendingPose"]
    );
    mutate(
        &client,
        "open_project",
        json!({"path":"offset-saved/project.peachy","discard_changes":true}),
    )
    .await;
    let reopened = doc(&client).await;
    assert_eq!(reopened["document"], final_state["document"]);
    assert_eq!(reopened["state"]["hasCycleOffsetMemory"], false);
    assert_eq!(reopened["state"]["hasPendingEdits"], false);
    assert_eq!(reopened["state"]["canUndo"], false);
    assert_eq!(reopened["state"]["canRedo"], false);
    assert_eq!(fs::read(root.0.join("offset.peachy")).unwrap(), source);
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn stdio_cycle_offset_stale_wire_atomicity_and_explicit_reset_preserve_redo() {
    let root = Sandbox::new();
    fixture(&root.0);
    let client = start(&root.0).await;
    success(
        call(
            &client,
            "open_project",
            json!({"expected_revision":0,"path":"offset.peachy"}),
        )
        .await,
    );
    offset(&client, &[1, 2], 0.125).await;
    mutate(
        &client,
        "apply_commands",
        json!({"commands":[{"command":"renameAnimation","animation":1,"name":"redo marker"}]}),
    )
    .await;
    mutate(&client, "history", json!({"action":"undo"})).await;
    let before_fake = doc(&client).await;
    let fake = mutate(
        &client,
        "offset_animation_keys",
        json!({"animation":0,
        "keys":[{"type":"bone","bone":1,"property":"y","time":0},
                {"type":"bone","bone":1,"property":"y","time":1}],
        "range":{"start":0,"end":1},"delta":0.125}),
    )
    .await;
    assert_eq!(fake["keys"], json!([]));
    assert_eq!(fake["boundaryKeys"], json!([]));
    assert_eq!(fake["phases"], json!([]));
    assert_eq!(fake["mappings"].as_array().unwrap().len(), 2);
    assert!(
        fake["mappings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|mapping| mapping["target"].is_null())
    );
    let mut after_fake = doc(&client).await;
    assert_eq!(
        after_fake["state"]["revision"].as_u64().unwrap(),
        before_fake["state"]["revision"].as_u64().unwrap() + 1
    );
    after_fake["state"]["revision"] = before_fake["state"]["revision"].clone();
    assert_eq!(
        after_fake, before_fake,
        "Only-fake receipt changed native authoring state or redo"
    );
    let state = doc(&client).await;
    assert_eq!(state["state"]["canRedo"], true);
    let valid = json!({"expected_revision":state["state"]["revision"],"animation":0,
        "keys":selection(&state["document"],&[1,2]),"range":{"start":0,"end":1},"delta":0.125});
    let key = valid["keys"]
        .as_array()
        .unwrap()
        .iter()
        .find(|key| {
            key["bone"] == 1
                && key["time"].as_f64().unwrap() > 0.
                && key["time"].as_f64().unwrap() < 1.
        })
        .unwrap()
        .clone();
    for (field, value) in [
        ("expected_revision", json!(0)),
        ("keys", json!([])),
        ("keys", json!([key.clone(), key.clone()])),
        (
            "keys",
            json!([key.clone(),{"type":"bone","bone":1,"property":"y","time":0.123456789}]),
        ),
        ("keys", json!([{"type":"drawOrder","time":0}])),
        (
            "keys",
            json!([{"type":"bone","bone":1,"property":{"y":null},"time":0}]),
        ),
        ("keys", json!([["bone", 1, "y", 0]])),
        ("keys", Value::Null),
        ("range", json!([0, 1])),
        ("range", json!({"start":0,"end":0})),
        ("range", json!({"start":-0.1,"end":1})),
        ("range", json!({"start":0,"end":1,"extra":1})),
        ("delta", json!(1e100)),
        ("delta", Value::Null),
        ("extra", json!(true)),
    ] {
        let mut candidate = valid.clone();
        candidate[field] = value;
        rejected(&client, "offset_animation_keys", candidate).await;
    }
    rejected(
        &client,
        "reset_cycle_offset_memory",
        json!({"expected_revision":0}),
    )
    .await;
    rejected(
        &client,
        "reset_cycle_offset_memory",
        json!({"expected_revision":state["state"]["revision"],"range":{}}),
    )
    .await;
    // Installed single-key selection shifts its WHOLE property track. The
    // other owner's track and every unrelated animation stay untouched.
    let single_source = key.clone();
    let whole = mutate(
        &client,
        "offset_animation_keys",
        json!({"animation":0,"keys":[key],
        "range":{"start":0,"end":1},"delta":0.125}),
    )
    .await;
    // Shrinking to Driver preserves Driver's existing original curve and phase.
    assert_eq!(phases(&whole), vec![0.25]);
    assert!(whole["keys"].as_array().unwrap().len() > 1);
    assert_eq!(whole["mappings"].as_array().unwrap().len(), 1);
    assert_eq!(whole["mappings"][0]["source"], single_source);
    assert!(whole["mappings"][0].get("target").is_some());
    assert!(
        whole["keys"]
            .as_array()
            .unwrap()
            .iter()
            .all(|key| key["bone"] == 1 && key["property"] == "y")
    );
    let single_seed = doc(&client).await;
    assert_ne!(
        single_seed["document"]["animations"][0]["tracks"][0],
        state["document"]["animations"][0]["tracks"][0]
    );
    assert_eq!(
        single_seed["document"]["animations"][0]["tracks"][1],
        state["document"]["animations"][0]["tracks"][1]
    );
    assert_eq!(
        single_seed["document"]["animations"][1],
        state["document"]["animations"][1]
    );
    // Follower departed on shrink. Its return is a new TrackId, so BOTH current
    // tracks are recaptured, rather than reviving Follower's old origin/phase.
    let returned = offset(&client, &[1, 2], 0.125).await;
    assert_eq!(phases(&returned), vec![0.125, 0.125]);
    mutate(&client, "history", json!({"action":"undo"})).await;
    assert_eq!(doc(&client).await["document"], single_seed["document"]);
    mutate(&client, "history", json!({"action":"undo"})).await;
    assert_eq!(doc(&client).await["document"], state["document"]);
    // Rename an affected owner: every key still exists, but its remembered context is stale.
    mutate(
        &client,
        "apply_commands",
        json!({"commands":[{"command":"renameBone","bone":1,"name":"changed source identity"}]}),
    )
    .await;
    let stale = doc(&client).await;
    rejected(
        &client,
        "offset_animation_keys",
        json!({"expected_revision":stale["state"]["revision"],"animation":0,
        "keys":selection(&stale["document"],&[2]),"range":{"start":0,"end":1},"delta":0.125}),
    )
    .await;
    mutate(&client, "history", json!({"action":"undo"})).await;
    let before_reset = doc(&client).await;
    assert_eq!(before_reset["state"]["canRedo"], true);
    let reset = mutate(&client, "reset_cycle_offset_memory", json!({})).await;
    assert_eq!(reset["hasCycleOffsetMemory"], false);
    let after_reset = doc(&client).await;
    assert_eq!(after_reset["document"], before_reset["document"]);
    for field in [
        "pendingPose",
        "hasPendingEdits",
        "canUndo",
        "canRedo",
        "dirty",
    ] {
        assert_eq!(after_reset["state"][field], before_reset["state"][field]);
    }
    assert_eq!(
        after_reset["state"]["revision"].as_u64().unwrap(),
        before_reset["state"]["revision"].as_u64().unwrap() + 1
    );
    // Explicit reset permits a fresh current-track cohort after stale validation.
    let recaptured = offset(&client, &[1, 2], 0.125).await;
    assert_eq!(phases(&recaptured), vec![0.125, 0.125]);
    mutate(&client, "history", json!({"action":"undo"})).await;
    assert_eq!(doc(&client).await["state"]["hasCycleOffsetMemory"], false);
    mutate(
        &client,
        "create_project",
        json!({"name":"New empty cache","fps":60,"asset_root":".","discard_changes":true}),
    )
    .await;
    assert_eq!(doc(&client).await["state"]["hasCycleOffsetMemory"], false);
    client.cancel().await.unwrap();
}
