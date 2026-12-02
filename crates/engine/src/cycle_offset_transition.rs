//! Reanchor a prefix curve when Cycle Offset changes its right boundary value.
use peachy_document::{Curve, Keyframe};

/// Keep the original left control; use a measured incoming right control or
/// the editor's generated-seam default. X coordinates are normalized to the
/// unchanged segment times, while the supplied right Y coordinate is absolute.
pub(crate) fn incoming_curve(
    curve: Curve,
    left_value: f32,
    original_right_value: f32,
    new_right_value: f32,
    incoming: Option<[f32; 2]>,
) -> Result<Curve, String> {
    if ![left_value, original_right_value, new_right_value]
        .into_iter()
        .all(f32::is_finite)
        || !curve.handles_valid()
        || incoming.is_some_and(|control| !control.into_iter().all(f32::is_finite))
    {
        return Err("Cycle Offset incoming curve needs finite endpoints and controls".into());
    }
    let (handles, offset) = match curve {
        Curve::Linear | Curve::Stepped => return Ok(curve),
        Curve::Bezier(handles) => (handles, false),
        Curve::BezierOffset(handles) => (handles, true),
    };
    let left = f64::from(left_value);
    let first_offset = if offset {
        f64::from(handles[1])
    } else {
        (f64::from(original_right_value) - left) * f64::from(handles[1])
    };
    let [right_x, right_y] = incoming.unwrap_or([2. / 3., new_right_value]);
    let right_offset = f64::from(right_y) - left;
    let span = f64::from(new_right_value) - left;
    let encode = |first_y: f64, second_y: f64| {
        let result = [handles[0], first_y as f32, right_x, second_y as f32];
        result.into_iter().all(f32::is_finite).then_some(result)
    };
    if !offset
        && span != 0.
        && let Some(handles) = encode(first_offset / span, right_offset / span)
    {
        return Ok(Curve::Bezier(handles));
    }
    encode(first_offset, right_offset)
        .map(Curve::BezierOffset)
        .ok_or_else(|| "Cycle Offset incoming curve exceeds finite handle coordinates".into())
}

/// Project the new loop's endpoint tangents into adjacent original segments.
/// Callers supply fresh copies of the original outside keys for every preview.
pub(crate) fn boundary_curves(
    original: &[Keyframe],
    shifted: &mut [Keyframe],
    before: &mut [Keyframe],
    after: &[Keyframe],
    phase: f32,
) -> Result<(), String> {
    if phase == 0. {
        return Ok(());
    }
    if !phase.is_finite()
        || phase < 0.
        || original.len() < 2
        || shifted.len() < 2
        || original
            .iter()
            .chain(shifted.iter())
            .chain(before.iter())
            .chain(after)
            .any(|key| {
                !key.time.is_finite() || !key.value.is_finite() || !key.curve.handles_valid()
            })
    {
        return Err("Cycle Offset boundary curves need finite keys, controls and phase".into());
    }
    let first = shifted[0];
    let last = shifted[shifted.len() - 1];
    let original_first = original[0];
    let original_last = original[original.len() - 1];
    let prefix = before
        .last()
        .copied()
        .map(|left| -> Result<Curve, String> {
            let duration = f64::from(first.time) - f64::from(left.time);
            if duration <= 0. {
                return Err("Cycle Offset prefix needs ordered endpoint times".into());
            }
            let right = match left.curve {
                Curve::Linear | Curve::Stepped => None,
                Curve::Bezier(_) | Curve::BezierOffset(_) => Some([
                    2. / 3.,
                    finite_control(
                        f64::from(first.value) - tangent(first, shifted[1], true)? * duration / 3.,
                    )?,
                ]),
            };
            incoming_curve(
                left.curve,
                left.value,
                original_first.value,
                first.value,
                right,
            )
        })
        .transpose()?;
    let outgoing = after
        .first()
        .copied()
        .map(|right| -> Result<Curve, String> {
            match first.curve {
                Curve::Linear | Curve::Stepped => Ok(first.curve),
                Curve::Bezier(_) | Curve::BezierOffset(_) => {
                    let duration = f64::from(right.time) - f64::from(last.time);
                    if duration <= 0. {
                        return Err("Cycle Offset suffix needs ordered endpoint times".into());
                    }
                    let near = tangent(shifted[shifted.len() - 2], last, false)? * duration / 3.;
                    let (far_x, far_y) = match original_last.curve {
                        Curve::Bezier(handles) => (
                            handles[2],
                            f64::from(original_last.value)
                                + (f64::from(right.value) - f64::from(original_last.value))
                                    * f64::from(handles[3]),
                        ),
                        Curve::BezierOffset(handles) => (
                            handles[2],
                            f64::from(original_last.value) + f64::from(handles[3]),
                        ),
                        Curve::Linear | Curve::Stepped => (2. / 3., f64::from(right.value)),
                    };
                    let far = far_y - f64::from(last.value);
                    let span = f64::from(right.value) - f64::from(last.value);
                    let encode = |first_y: f64, second_y: f64| {
                        let handles = [1. / 3., first_y as f32, far_x, second_y as f32];
                        handles.into_iter().all(f32::is_finite).then_some(handles)
                    };
                    if matches!(first.curve, Curve::Bezier(_))
                        && span != 0.
                        && let Some(handles) = encode(near / span, far / span)
                    {
                        return Ok(Curve::Bezier(handles));
                    }
                    encode(near, far).map(Curve::BezierOffset).ok_or_else(|| {
                        "Cycle Offset outgoing boundary exceeds finite controls".into()
                    })
                }
            }
        })
        .transpose()?;
    // Compute every candidate before publishing either boundary curve.
    if let Some(curve) = prefix {
        before.last_mut().unwrap().curve = curve;
    }
    if let Some(curve) = outgoing {
        shifted.last_mut().unwrap().curve = curve;
    }
    Ok(())
}

fn finite_control(value: f64) -> Result<f32, String> {
    let value = value as f32;
    if value.is_finite() {
        Ok(value)
    } else {
        Err("Cycle Offset boundary projection exceeds finite controls".into())
    }
}

fn tangent(left: Keyframe, right: Keyframe, start: bool) -> Result<f64, String> {
    let (handles, offset) = match left.curve {
        Curve::Linear | Curve::Stepped => return Ok(0.),
        Curve::Bezier(handles) => (handles, false),
        Curve::BezierOffset(handles) => (handles, true),
    };
    let duration = f64::from(right.time) - f64::from(left.time);
    if duration <= 0. {
        return Err("Cycle Offset tangent needs ordered endpoint times".into());
    }
    let span = f64::from(right.value) - f64::from(left.value);
    let (x, y) = if start {
        (
            f64::from(handles[0]),
            if offset {
                f64::from(handles[1])
            } else {
                span * f64::from(handles[1])
            },
        )
    } else {
        (
            1. - f64::from(handles[2]),
            if offset {
                span - f64::from(handles[3])
            } else {
                span * (1. - f64::from(handles[3]))
            },
        )
    };
    let slope = y / (duration * x);
    if slope.is_finite() {
        Ok(slope)
    } else {
        Err("Cycle Offset boundary tangent must be finite".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() <= 0.0001,
            "{actual} != {expected}"
        );
    }

    #[test]
    fn incoming_curve_matches_native_generated_seam_prefix_controls() {
        // Installed Spine 4.3.26: 0:101 -> .25:8 with absolute controls
        // [.03,130,.19,-20], then an inner-loop offset changes the end to
        // -9.33333. The first control stays; the right becomes flat at 2/3.
        let original = Curve::Bezier([0.03 / 0.25, 29. / -93., 0.19 / 0.25, -121. / -93.]);
        let Curve::Bezier(handles) = incoming_curve(original, 101., 8., -9.33333, None).unwrap()
        else {
            panic!("Expected normalized Bezier");
        };
        close(handles[0] * 0.25, 0.03);
        close(101. + (-9.33333 - 101.) * handles[1], 130.);
        close(handles[2] * 0.25, 0.16666667);
        close(101. + (-9.33333 - 101.) * handles[3], -9.33333);
        assert_eq!(handles[3], 1.);
    }

    #[test]
    fn incoming_curve_keeps_offset_flavor_and_uses_explicit_right_control() {
        let original = Curve::BezierOffset([0.12, 29., 0.76, -121.]);
        let result = incoming_curve(original, 101., 8., -9.33333, Some([0.7, -20.])).unwrap();
        assert_eq!(result, Curve::BezierOffset([0.12, 29., 0.7, -121.]));
        let original = Curve::BezierOffset([-0., -0., 0.8, 1.]);
        let Curve::BezierOffset(handles) = incoming_curve(original, 0., 8., 3., None).unwrap()
        else {
            unreachable!()
        };
        assert_eq!(handles[0].to_bits(), (-0_f32).to_bits());
        assert_eq!(handles[1].to_bits(), (-0_f32).to_bits());
        assert_eq!(handles[2], 2. / 3.);
        assert_eq!(handles[3], 3.);
    }

    #[test]
    fn incoming_curve_equal_or_unrepresentable_normalized_span_uses_offsets() {
        let original = Curve::Bezier([0.2, 0.5, 0.8, 0.25]);
        assert_eq!(
            incoming_curve(original, 10., 20., 10., None).unwrap(),
            Curve::BezierOffset([0.2, 5., 2. / 3., 0.])
        );
        assert_eq!(
            incoming_curve(original, 10., 20., 10., Some([0.9, -20.])).unwrap(),
            Curve::BezierOffset([0.2, 5., 0.9, -30.])
        );
        assert_eq!(
            incoming_curve(original, 0., 40., f32::from_bits(1), None).unwrap(),
            Curve::BezierOffset([0.2, 20., 2. / 3., f32::from_bits(1)])
        );
    }

    #[test]
    fn incoming_curve_preserves_linear_and_stepped_and_refuses_nonfinite_controls() {
        for curve in [Curve::Linear, Curve::Stepped] {
            assert_eq!(incoming_curve(curve, 101., 8., -9., None).unwrap(), curve);
        }
        let curve = Curve::Bezier([0.2, 0.5, 0.8, 0.25]);
        for (left, old_right, new_right, incoming) in [
            (f32::NAN, 8., 9., None),
            (0., f32::INFINITY, 9., None),
            (0., 8., f32::NEG_INFINITY, None),
            (0., 8., 9., Some([f32::NAN, 9.])),
            (0., 8., 9., Some([0.8, f32::INFINITY])),
        ] {
            assert!(incoming_curve(curve, left, old_right, new_right, incoming).is_err());
        }
        assert!(
            incoming_curve(
                Curve::BezierOffset([0.2, f32::NAN, 0.8, 0.]),
                0.,
                8.,
                9.,
                None
            )
            .is_err()
        );
        assert!(
            incoming_curve(
                Curve::BezierOffset([0.2, 1., 0.8, 2.]),
                -f32::MAX,
                0.,
                f32::MAX,
                None,
            )
            .is_err()
        );
    }

    fn key(time: f32, value: f32) -> Keyframe {
        Keyframe {
            time,
            value,
            curve: Curve::Linear,
        }
    }

    fn absolute_curve(left: Keyframe, right: Keyframe, controls: [f32; 4]) -> Curve {
        Curve::Bezier([
            (controls[0] - left.time) / (right.time - left.time),
            (controls[1] - left.value) / (right.value - left.value),
            (controls[2] - left.time) / (right.time - left.time),
            (controls[3] - left.value) / (right.value - left.value),
        ])
    }

    fn controls(left: Keyframe, right: Keyframe) -> [f32; 4] {
        let (handles, offset) = match left.curve {
            Curve::Bezier(handles) => (handles, false),
            Curve::BezierOffset(handles) => (handles, true),
            _ => panic!("Expected Bezier controls"),
        };
        [
            left.time + (right.time - left.time) * handles[0],
            left.value
                + if offset {
                    handles[1]
                } else {
                    (right.value - left.value) * handles[1]
                },
            left.time + (right.time - left.time) * handles[2],
            left.value
                + if offset {
                    handles[3]
                } else {
                    (right.value - left.value) * handles[3]
                },
        ]
    }

    #[test]
    fn boundary_curves_match_native_curved_seam_projection_and_original_far_controls() {
        // Native 09_inner_bezier_seam +30 frames. The internal split keys below
        // are independently supplied native output, not produced by this helper.
        let after = [key(1.5, 101.)];
        let mut original = [key(0.25, 8.), key(0.5, 30.), key(0.95, -18.), key(1.25, 8.)];
        original[1].curve = absolute_curve(original[1], original[2], [0.58, 42., 0.8, -10.]);
        original[3].curve = absolute_curve(original[3], after[0], [1.3, 25., 1.45, 65.]);
        let mut before = [key(0., 101.)];
        before[0].curve = absolute_curve(before[0], original[0], [0.03, 130., 0.19, -20.]);
        let prefix = before;
        let mut shifted = [
            key(0.25, 5.784454),
            key(0.45, -18.),
            key(0.75, 8.),
            key(1., 30.),
            key(1.25, 5.784454),
        ];
        shifted[0].curve = absolute_curve(
            shifted[0],
            shifted[1],
            [0.319986, -4.494553, 0.3905, -14.826667],
        );
        shifted[3].curve = absolute_curve(
            shifted[3],
            shifted[4],
            [1.0482668, 37.24, 1.147495, 21.418915],
        );
        let interior = shifted;
        boundary_curves(&original, &mut shifted, &mut before, &after, 0.5).unwrap();
        for (actual, expected) in controls(before[0], shifted[0])
            .into_iter()
            .zip([0.03, 130., 0.16666667, 18.02382])
        {
            close(actual, expected);
        }
        for (actual, expected) in controls(shifted[4], after[0])
            .into_iter()
            .zip([1.3333334, -6.925854, 1.45, 65.])
        {
            close(actual, expected);
        }
        assert_eq!(&shifted[..4], &interior[..4]);
        assert_eq!(before[0].time, 0.);
        assert_eq!(before[0].value, 101.);
        // Companion native control: a formerly Linear outgoing segment gets
        // the same near tangent, with a default flat far control at 2/3.
        original[3].curve = Curve::Linear;
        shifted = interior;
        before = prefix;
        boundary_curves(&original, &mut shifted, &mut before, &after, 0.5).unwrap();
        for (actual, expected) in controls(shifted[4], after[0])
            .into_iter()
            .zip([1.3333334, -6.925854, 1.4166666, 101.])
        {
            close(actual, expected);
        }
    }

    #[test]
    fn boundary_curves_keep_linear_and_stepped_transitions_and_phase_zero_raw() {
        let after = [key(1.5, 101.)];
        let mut original = [key(0.25, 8.), key(1.25, 8.)];
        original[1].curve = absolute_curve(original[1], after[0], [1.3, 25., 1.45, 65.]);
        let mut before = [key(0., 101.)];
        before[0].curve = absolute_curve(before[0], original[0], [0.03, 130., 0.19, -20.]);
        let prefix = before;
        let mut shifted = original;
        boundary_curves(&original, &mut shifted, &mut before, &after, 0.).unwrap();
        assert_eq!(shifted, original);
        assert_eq!(before, prefix);
        for kind in [Curve::Linear, Curve::Stepped] {
            before = prefix;
            shifted = [key(0.25, -9.33333), key(1.25, -9.33333)];
            shifted[0].curve = kind;
            boundary_curves(&original, &mut shifted, &mut before, &after, 0.2).unwrap();
            assert_eq!(shifted[1].curve, kind);
            for (actual, expected) in controls(before[0], shifted[0])
                .into_iter()
                .zip([0.03, 130., 0.16666667, -9.33333])
            {
                close(actual, expected);
            }
            for prefix_kind in [Curve::Linear, Curve::Stepped] {
                before[0].curve = prefix_kind;
                boundary_curves(&original, &mut shifted, &mut before, &after, 0.2).unwrap();
                assert_eq!(before[0].curve, prefix_kind);
            }
        }
    }

    #[test]
    fn boundary_curves_nonfinite_tangent_refuses_before_either_boundary_changes() {
        let original = [key(0.25, 8.), key(1.25, 8.)];
        let after = [key(1.5, 101.)];
        let mut shifted = [key(0.25, 8.), key(0.5, 30.), key(1.25, 8.)];
        shifted[0].curve = Curve::Bezier([0.2, 0.5, 0.8, 0.5]);
        shifted[1].curve = Curve::Bezier([0.2, 0.5, 1., 0.5]);
        let mut before = [key(0., 101.)];
        before[0].curve = Curve::Bezier([0.2, 0.5, 0.8, 0.5]);
        let shifted_raw = shifted;
        let before_raw = before;
        assert!(boundary_curves(&original, &mut shifted, &mut before, &after, 0.2).is_err());
        assert_eq!(shifted, shifted_raw);
        assert_eq!(before, before_raw);
    }
}
