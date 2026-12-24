use super::*;
// Single-stroke lettering belongs to the dashed link. The validator replays
// the entire prefix and checks the remaining dashes and final hook separately.
pub(crate) fn octave_prefix(delta: i8, x: f64, y: f64) -> (Vec<Command>, f64) {
    let text = match delta {
        12 => "(8va)",
        -12 => "(8vb)",
        24 => "(15ma)",
        -24 => "(15mb)",
        36 => "(22ma)",
        _ => "(22mb)",
    };
    let mut at = x;
    let mut commands = Vec::new();
    for c in text.chars() {
        let (width, coords): (f64, &[(i8, i8)]) = match c {
            '(' => (3., &[(3, 0), (1, 3), (0, 6), (0, 10), (1, 13), (3, 16)]),
            ')' => (3., &[(0, 0), (2, 3), (3, 6), (3, 10), (2, 13), (0, 16)]),
            '8' => (
                7.,
                &[
                    (4, 8),
                    (1, 6),
                    (1, 3),
                    (3, 2),
                    (5, 2),
                    (7, 3),
                    (7, 6),
                    (4, 8),
                    (1, 10),
                    (0, 12),
                    (1, 14),
                    (3, 15),
                    (5, 15),
                    (7, 14),
                    (7, 11),
                    (4, 8),
                ],
            ),
            '1' => (4., &[(0, 5), (4, 2), (4, 15)]),
            '2' => (
                7.,
                &[(0, 5), (2, 2), (5, 2), (7, 4), (7, 7), (0, 15), (7, 15)],
            ),
            '5' => (
                7.,
                &[
                    (7, 2),
                    (1, 2),
                    (0, 8),
                    (3, 7),
                    (6, 8),
                    (7, 10),
                    (7, 13),
                    (5, 15),
                    (2, 15),
                    (0, 14),
                ],
            ),
            'v' => (8., &[(0, 7), (3, 15), (4, 15), (8, 7)]),
            'a' => (
                7.,
                &[
                    (7, 7),
                    (7, 15),
                    (7, 9),
                    (5, 7),
                    (2, 7),
                    (0, 10),
                    (0, 13),
                    (2, 15),
                    (5, 15),
                    (7, 13),
                ],
            ),
            'b' => (
                7.,
                &[
                    (0, 2),
                    (0, 15),
                    (0, 9),
                    (2, 7),
                    (5, 7),
                    (7, 9),
                    (7, 13),
                    (5, 15),
                    (2, 15),
                    (0, 13),
                ],
            ),
            _ => (
                12.,
                &[
                    (0, 7),
                    (0, 15),
                    (0, 9),
                    (2, 7),
                    (4, 7),
                    (6, 9),
                    (6, 15),
                    (6, 9),
                    (8, 7),
                    (10, 7),
                    (12, 9),
                    (12, 15),
                ],
            ),
        };
        for (i, &(u, v)) in coords.iter().enumerate() {
            let p = Point {
                x: at + 0.078 * f64::from(u),
                y: y + 0.081 * f64::from(v),
            };
            commands.push(if i == 0 {
                Command::Move(p)
            } else {
                Command::Line(p)
            });
        }
        at += (width + 3.) * 0.078;
    }
    (commands, at + 0.16)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_honours_register_side_and_reserved_space() {
        let mut variants = Vec::new();
        for n in [12, -12, 24, -24, 36, -36] {
            let (cmds, end) = octave_prefix(n, 10., 20.);
            assert!(end < 15. && end > 12.);
            assert_eq!(
                cmds[0],
                Command::Move(Point {
                    x: 10. + 3. * 0.078,
                    y: 20.
                })
            );
            assert!(!variants.contains(&cmds));
            variants.push(cmds);
        }
    }
}
