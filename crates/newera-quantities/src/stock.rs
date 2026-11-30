//! Cutting pieces from lengths of stock: boards, bars, profiles.

/// Offcuts shorter than this are thrown away, cm.
pub(crate) const KEEP: f64 = 10.0;

/// One piece cut from a length of stock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cut<T> {
    /// What the piece is for.
    pub(crate) owner: T,
    /// Length of stock it comes from (0-based) and where on it it starts, cm.
    pub(crate) bar: usize,
    pub(crate) at: f64,
    pub(crate) length: f64,
}

/// Cuts the pieces from lengths of `bar` cm, longest first, each from the
/// offcut that fits it best and a new length only when none does; every cut
/// takes `kerf` cm, a piece as long as the stock none. Pieces longer than
/// the stock are left out. Gives the pieces and the lengths used.
pub(crate) fn cut<T: Copy>(pieces: &[(T, f64)], bar: f64, kerf: f64) -> (Vec<Cut<T>>, usize) {
    let mut order: Vec<&(T, f64)> = pieces
        .iter()
        .filter(|p| p.1 > 1e-3 && p.1 <= bar + 1e-6)
        .collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    // (length of stock, where what is left on it starts)
    let mut free: Vec<(usize, f64)> = Vec::new();
    let mut out = Vec::new();
    let mut bars = 0;
    for &&(owner, len) in &order {
        let takes = |at: f64| {
            if at < 1e-9 && len >= bar - 1e-6 {
                len
            } else {
                len + kerf
            }
        };
        let fit = free
            .iter()
            .enumerate()
            .filter(|(_, f)| bar - f.1 >= takes(f.1) - 1e-6)
            .min_by(|a, b| (bar - a.1.1).total_cmp(&(bar - b.1.1)))
            .map(|(k, _)| k);
        let k = if let Some(k) = fit {
            k
        } else {
            free.push((bars, 0.0));
            bars += 1;
            free.len() - 1
        };
        let (index, at) = free[k];
        out.push(Cut {
            owner,
            bar: index,
            // Rounded at both ends, so the list adds up along the stock.
            at: (at * 10.0).round() / 10.0,
            length: (((at + len) * 10.0).round() - (at * 10.0).round()) / 10.0,
        });
        let used = at + takes(at);
        if bar - used >= KEEP {
            free[k].1 = used;
        } else {
            free.remove(k);
        }
    }
    (out, bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_pieces_come_from_offcuts_and_whole_lengths_take_no_kerf() {
        // 250 whole; 150 and 90 from one more (150.3 + 90.3 ≤ 250); 60 from
        // a third; 300 is longer than the stock.
        let (cuts, bars) = cut(
            &[(1, 250.0), (2, 150.0), (3, 90.0), (4, 60.0), (5, 300.0)],
            250.0,
            0.3,
        );
        assert_eq!(bars, 3);
        assert_eq!(cuts.len(), 4);
        assert!(cuts.iter().all(|c| c.owner != 5));
        let third = cuts.iter().find(|c| c.owner == 4).unwrap();
        assert_eq!(third.bar, 2);
        // Three 80.06 cm pieces on one 250 cm length meet end to end once
        // the kerf is added.
        let (cuts, bars) = cut(&[(1, 80.06), (2, 80.06), (3, 80.06)], 250.0, 0.0);
        assert_eq!(bars, 1);
        for w in cuts.windows(2) {
            assert!((w[0].at + w[0].length - w[1].at).abs() < 1e-9, "{cuts:?}");
        }
    }
}
