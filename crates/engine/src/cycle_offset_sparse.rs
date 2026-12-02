//! Whole-clip Offset for a track with a held gap at one or both clip bounds.
//! Source anchors stay distinct. Matching held ends need no boundary keys until
//! an authored anchor reaches the clip end. Unequal source endpoints refuse.
use crate::{CycleOffsetRange, curve_value, cycle_offset::moved_time};
use peachy_document::{Curve, Keyframe};
use std::collections::BTreeSet;

#[derive(Debug)]
pub(crate) struct SparseOffset {
    pub keys: Vec<Keyframe>,
    /// One accepted time per authored source anchor, in source order.
    pub anchors: Vec<f32>,
    /// Only actually stored clip-boundary identities, in time order.
    pub boundaries: Vec<f32>,
}

fn identity(time: f32) -> u32 {
    if time == 0. { 0 } else { time.to_bits() }
}

pub(crate) fn shift(
    original: &[Keyframe],
    range: CycleOffsetRange,
    phase: f32,
) -> Result<SparseOffset, String> {
    let duration = range.end - range.start;
    if !range.start.is_finite()
        || !range.end.is_finite()
        || range.start < 0.
        || !duration.is_finite()
        || duration <= 0.
        || !phase.is_finite()
        || phase < 0.
        || phase >= duration
    {
        return Err("Sparse Cycle Offset needs finite ordered bounds and a canonical phase".into());
    }
    let Some((first, last)) = original.first().zip(original.last()) else {
        return Err("Sparse Cycle Offset needs at least two source keys".into());
    };
    if original.len() < 2
        || original.iter().any(|key| {
            !key.time.is_finite()
                || !key.value.is_finite()
                || key.time < range.start
                || key.time > range.end
                || match key.curve {
                    Curve::Bezier(handles) | Curve::BezierOffset(handles) => {
                        handles.iter().any(|value| !value.is_finite())
                    }
                    _ => false,
                }
        })
        || original.windows(2).any(|pair| pair[0].time >= pair[1].time)
    {
        return Err(
            "Sparse Cycle Offset needs ordered finite source keys inside its bounds".into(),
        );
    }
    if first.time == range.start && last.time == range.end {
        return Err("Sparse Cycle Offset needs a held gap at a clip bound".into());
    }
    if first.value != last.value {
        return Err("Sparse Cycle Offset first and last values must match".into());
    }
    if phase == 0. {
        return Ok(SparseOffset {
            keys: original.to_vec(),
            anchors: original.iter().map(|key| key.time).collect(),
            boundaries: [range.start, range.end]
                .into_iter()
                .filter(|time| {
                    original
                        .iter()
                        .any(|key| identity(key.time) == identity(*time))
                })
                .collect(),
        });
    }
    let mut anchors = Vec::with_capacity(original.len());
    let mut keys = Vec::with_capacity(original.len() + 2);
    let mut seen = BTreeSet::new();
    let mut at_seam = None;
    for (index, source) in original.iter().enumerate() {
        // The native partial-track control keeps its selected last authored
        // key at the closing end when it lands there exactly. The matching
        // start is a generated hold, not that anchor's wrapped identity.
        let time = if index == original.len() - 1 && (source.time - range.start) + phase == duration
        {
            range.end
        } else {
            moved_time(source.time, range, phase)?
        };
        if !seen.insert(identity(time)) {
            return Err("Sparse Cycle Offset authored anchor times collapse".into());
        }
        if identity(time) == identity(range.start) {
            at_seam = Some(index);
        }
        anchors.push(time);
        keys.push(Keyframe { time, ..*source });
    }
    let crossed = original
        .iter()
        .any(|key| (key.time - range.start) + phase >= duration);
    if crossed {
        let terminal_at_end = identity(keys[original.len() - 1].time) == identity(range.end);
        // Once its held tail becomes internal, it holds to the next cycle's
        // first authored key. The original unused terminal curve is not a
        // segment across that gap. Leave it raw while it remains terminal.
        if !terminal_at_end {
            keys[original.len() - 1].curve = Curve::Stepped;
        }
        let value = if terminal_at_end {
            keys.push(Keyframe {
                time: range.start,
                value: last.value,
                curve: Curve::Stepped,
            });
            last.value
        } else if let Some(index) = at_seam {
            original[index].value
        } else {
            let cut = range.end - phase;
            if !cut.is_finite() || cut <= range.start || cut >= range.end {
                return Err("Sparse Cycle Offset seam is not representable".into());
            }
            let (value, after) = if cut < first.time {
                (first.value, Curve::Stepped)
            } else {
                let index = original
                    .windows(2)
                    .position(|pair| pair[0].time < cut && cut < pair[1].time)
                    .ok_or("Sparse Cycle Offset seam identity is ambiguous after f32 retiming")?;
                let (left, right) = (original[index], original[index + 1]);
                let progress = (cut - left.time) / (right.time - left.time);
                let value = curve_value(left.curve, progress, left.value, right.value);
                if !value.is_finite() {
                    return Err("Sparse Cycle Offset seam value must be finite".into());
                }
                let (before, after) = crate::color_curve_split::split(
                    left.curve,
                    [left.time, cut, right.time],
                    [left.value, value, right.value],
                    value,
                )?;
                keys[index].curve = before;
                (value, after)
            };
            keys.push(Keyframe {
                time: range.start,
                value,
                curve: after,
            });
            value
        };
        if !terminal_at_end {
            keys.push(Keyframe {
                time: range.end,
                value,
                curve: Curve::Linear,
            });
        }
    }
    keys.sort_by(|left, right| left.time.total_cmp(&right.time));
    if keys.windows(2).any(|pair| pair[0].time >= pair[1].time) {
        return Err("Sparse Cycle Offset boundary keys collide".into());
    }
    let boundaries = [range.start, range.end]
        .into_iter()
        .filter(|time| keys.iter().any(|key| identity(key.time) == identity(*time)))
        .collect();
    Ok(SparseOffset {
        keys,
        anchors,
        boundaries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Vec<Keyframe> {
        [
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
        .collect()
    }
    fn range() -> CycleOffsetRange {
        CycleOffsetRange { start: 0., end: 2. }
    }
    fn close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 0.0001, "{actual} != {expected}");
    }
    fn points(actual: &[Keyframe], times: &[f32], values: &[f32]) {
        assert_eq!(actual.len(), times.len());
        for ((key, &time), &value) in actual.iter().zip(times).zip(values) {
            close(key.time, time);
            close(key.value, value);
        }
    }

    #[test]
    fn cycle_offset_sparse_native_uncrossed_track_keeps_only_authored_anchors() {
        // Installed Spine 4.3.26: outside driver seed +24 frames; follower's
        // final key makes the clip 120 frames although this track ends at90.
        let out = shift(&source(), range(), 0.4).unwrap();
        points(
            &out.keys,
            &[0.4, 0.65, 0.9, 1.35, 1.65, 1.9],
            &[101., 8., 30., -18., 8., 101.],
        );
        assert!(out.keys.iter().all(|key| key.curve == Curve::Linear));
        assert_eq!(out.anchors.len(), 6);
        assert!(out.boundaries.is_empty());
        assert_eq!(
            out.anchors,
            out.keys.iter().map(|key| key.time).collect::<Vec<_>>()
        );
    }

    #[test]
    fn cycle_offset_sparse_native_tail_at_clip_end_adds_held_start_and_closing_end() {
        // A further +6 frames, from the same remembered source, reaches120.
        let out = shift(&source(), range(), 0.5).unwrap();
        points(
            &out.keys,
            &[0., 0.5, 0.75, 1., 1.45, 1.75, 2.],
            &[101., 101., 8., 30., -18., 8., 101.],
        );
        assert_eq!(out.keys[0].curve, Curve::Stepped);
        assert!(out.keys[1..].iter().all(|key| key.curve == Curve::Linear));
        assert_eq!(out.anchors.last(), Some(&2.));
        assert!(!out.anchors.contains(&0.));
        assert_eq!(out.boundaries, [0., 2.]);
    }

    #[test]
    fn cycle_offset_sparse_native_wrap_splits_motion_and_holds_the_cyclic_gap() {
        // Installed Spine 4.3.26, total +36 frames: the shifted authored
        // terminal wraps strictly past120 and supplies the internal hold.
        let out = shift(&source(), range(), 0.6).unwrap();
        points(
            &out.keys,
            &[0., 0.1, 0.6, 0.85, 1.1, 1.55, 1.85, 2.],
            &[63.79995, 101., 101., 8., 30., -18., 8., 63.79995],
        );
        assert_eq!(out.keys[1].curve, Curve::Stepped);
        assert_eq!(out.boundaries, [0., 2.]);
        assert_eq!(out.anchors.len(), 6);
        close(*out.anchors.last().unwrap(), 0.1);
        assert!(!out.anchors.contains(&0.) && !out.anchors.contains(&2.));
    }

    #[test]
    fn cycle_offset_sparse_native_unequal_source_endpoints_refuse() {
        // Installed Spine 4.3.26 refuses even though a held tail separates
        // the final source key from the longer animation's closing bound.
        let mut original = source();
        original.last_mut().unwrap().value = 202.;
        let before = original.clone();
        for phase in [0., 0.4, 0.5, 0.6] {
            assert!(
                shift(&original, range(), phase)
                    .unwrap_err()
                    .contains("first and last")
            );
            assert_eq!(original, before);
        }
    }

    #[test]
    fn cycle_offset_sparse_zero_phase_preserves_raw_curves_and_nonzero_source_start() {
        let mut original = source();
        original[0].time = 0.1;
        original.last_mut().unwrap().time = 1.6;
        original.last_mut().unwrap().curve = Curve::BezierOffset([0.3, -0., 0.8, -17.]);
        let out = shift(&original, range(), 0.).unwrap();
        assert_eq!(out.keys, original);
        let Curve::BezierOffset(handles) = out.keys.last().unwrap().curve else {
            panic!("raw terminal curve lost")
        };
        assert_eq!(handles[1].to_bits(), (-0_f32).to_bits());
        assert_eq!(
            out.anchors,
            original.iter().map(|key| key.time).collect::<Vec<_>>()
        );
        assert!(out.boundaries.is_empty());
        let moved = shift(&original, range(), 0.1).unwrap();
        assert_eq!(moved.keys.len(), original.len());
        assert!(moved.boundaries.is_empty());
    }

    #[test]
    fn cycle_offset_sparse_unequal_held_head_and_invalid_phases_refuse() {
        let mut original = source();
        original[0].time = 0.1;
        original.last_mut().unwrap().value = 202.;
        assert!(
            shift(&original, range(), 0.4)
                .unwrap_err()
                .contains("first and last")
        );
        for phase in [-0.1, 2., f32::INFINITY, f32::NAN] {
            assert!(shift(&source(), range(), phase).is_err());
        }
    }
}
