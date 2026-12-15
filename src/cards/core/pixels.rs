pub fn blur(px: &mut [u8], w: usize, h: usize, radius: usize) {
    blur_pass(px, w, h, radius, true);
    blur_pass(px, w, h, radius, false);
}

pub fn blur_pass(px: &mut [u8], w: usize, h: usize, radius: usize, vertical: bool) {
    if radius == 0 || w == 0 || h == 0 {
        return;
    }
    let rad = radius + 1;
    let (outer, inner) = if vertical { (w, h) } else { (h, w) };
    let top = radius.min(inner - 1);
    let mut ring = vec![[0u8; 3]; rad];
    for o in 0..outer {
        let mut sums = [0i64; 3];
        let mut n = 0i64;
        let at_of = |i: usize| -> usize {
            if vertical {
                (i * w + o) * 4
            } else {
                (o * w + i) * 4
            }
        };
        for i in 0..=top {
            let at = at_of(i);
            for channel in 0..3 {
                sums[channel] += i64::from(px[at + channel]);
            }
            n += 1;
        }
        for i in 0..inner {
            let at = at_of(i);
            ring[i % rad] = [px[at], px[at + 1], px[at + 2]];
            for channel in 0..3 {
                px[at + channel] = (sums[channel] / n) as u8;
            }
            if i >= radius {
                let back = ring[(i - radius) % rad];
                for channel in 0..3 {
                    sums[channel] -= i64::from(back[channel]);
                }
                n -= 1;
            }
            if i + radius + 1 < inner {
                let next = at_of(i + radius + 1);
                for channel in 0..3 {
                    sums[channel] += i64::from(px[next + channel]);
                }
                n += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_blur_matches_expected_box() {
        let (w, h) = (8usize, 4usize);
        let mut px = vec![0u8; w * h * 4];
        for index in 0..w * h {
            px[index * 4 + 3] = 255;
        }
        px[(w + 3) * 4] = 255;
        let mut row = px.clone();
        blur_pass(&mut row, w, h, 1, false);
        assert_eq!(row[(w + 2) * 4], 85);
        assert_eq!(row[(w + 4) * 4], 85);
        assert_eq!(row[3 * 4], 0, "横向单遍不往上下扩散");
        let mut both = px.clone();
        blur(&mut both, w, h, 1);
        for index in 0..w * h {
            assert_eq!(both[index * 4 + 3], 255, "alpha 通道不参与模糊");
        }
        assert_eq!(both[(w + 3) * 4], 28, "两个方向都过硬边要压到 28");
        assert_eq!(both[3 * 4], 42, "纵向也要扩散一格");
        let mut untouched = px.clone();
        blur(&mut untouched, w, h, 0);
        assert_eq!(untouched, px, "半径 0 必须原样返回");
    }
}
