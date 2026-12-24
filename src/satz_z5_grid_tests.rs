use super::*;
use crate::{beispiel::*, z1, z2};
#[test]
fn exact_declared_height() -> Outcome<()> {
    let p = z1::plan(&input())?;
    for (mm, minimum, want) in [
        (72_698_504_233_600_u64, 19_100_024_192, 215_420_024_192_u64),
        (72_698_504_240_775, 19_100_024_233, 215_420_024_233),
    ] {
        for shortage in 0..=1 {
            let h = mm - 175 * shortage;
            assert_eq!(h % 175, 0);
            let room = h / 175 - 20 * D;
            assert_eq!(room, want - shortage);
            let mut s = style();
            s.paper_mm[1] = h as f64 / 1e12;
            s.margins_sp[0] = 8.0000012096;
            s.gap_sp = 0.5000024192;
            let m = z2::measure(&p, &s)?;
            let mut f = Framed::new(&p, &m, &s, &z1::bar_styles(&p)?, z2::LIGHT_HEAVY)?;
            f.grid = Some(Grid { top: 10 * D, room });
            let needs = [Need::Above {
                bar: 1,
                min: sp(minimum),
            }];
            let model = f.model(&needs)?;
            let e = model.line(0, 2, false)?.ext;
            println!(
                "room {room}, dimensions {:?}, actual {:?} bits {:?}",
                Grid::dimensions(&model, 0, 2)?,
                [e.above, e.gap(&s), e.below],
                [e.down, e.up, s.gap_sp]
            );
            let l = f.arrange(&needs);
            if shortage == 0 {
                let l = l?;
                assert_eq!(l.systems.len(), 1);
                assert_eq!(l.systems[0].bounds.bottom, sp(10 * D + room));
                assert_eq!(l.systems[0].staff_mid_y[0], sp(12 * D + minimum));
            } else {
                assert!(matches!(l, Err(Stop::Unresolved(_))))
            }
            assert!(
                f.arrange(&[Need::Above {
                    bar: 1,
                    min: sp(minimum + 1)
                }])
                .is_err()
            );
        }
    }
    Ok(())
}
