use super::*;
pub(super) fn paint(p: &mut Canvas) {
    p.sky(
        202,
        &[
            0x080f30, 0x0d1740, 0x131f51, 0x192860, 0x24346e, 0x303e7e, 0x424e93, 0x535fa4,
            0x6c71af, 0x8278af,
        ],
    );
    p.disc(
        318,
        95,
        &[
            (85, 0x233573),
            (74, 0x2d427e),
            (65, 0x43599b),
            (58, 0x787bb4),
            (53, 0xc6badc),
            (50, 0xfff5d9),
        ],
    );
    // Long irregular patches of moon rock, without a stipple texture.
    for (x, y, r) in [
        (290, 74, 8),
        (302, 68, 8),
        (309, 65, 6),
        (304, 80, 11),
        (315, 85, 7),
        (284, 95, 5),
        (292, 104, 9),
        (301, 109, 6),
        (309, 111, 9),
        (316, 124, 4),
        (335, 69, 7),
        (341, 74, 7),
        (348, 87, 5),
        (336, 124, 8),
        (349, 116, 4),
    ] {
        lake::tuft(p, x, y, r, 0xead7d5, x + y);
        lake::tuft(p, x + 2, y + 3, (r - 2).max(2), 0xf6e6d3, y);
    }
    for (x, y, w, r) in [
        (39, 123, 217, 63),
        (105, 125, 153, 34),
        (199, 146, 144, 18),
        (550, 102, 237, 59),
        (609, 118, 175, 41),
        (477, 125, 160, 24),
        (385, 154, 152, 15),
    ] {
        p.clouds(x, y, w, r, [0xbdafda, 0x716fa7, 0x383e78], x);
    }
    for (x, y) in [
        (192, 74),
        (244, 52),
        (390, 108),
        (426, 63),
        (175, 100),
        (250, 131),
        (480, 58),
    ] {
        p.stroke((x, y - 2), (x, y + 2), 0, 0xf2ddea);
        p.line(y, x - 1, x + 1, 0xffefdf);
    }
    p.hills(187, 34, 12, 0x39447e);
    p.hills(204, 28, 51, 0x292f61);
    p.hills(224, 27, 63, 0x1b2049);
    let sakura = [0x301f46, 0x56285f, 0x873776, 0xbf568d, 0xf180a6, 0xffbed1];
    for j in 0..32 {
        let x = j * 21;
        let r = (hash(j, 7) % 13) as i32 + 9;
        lake::crown(
            p,
            x,
            222 - r / 2,
            r,
            [0x111831, 0x121839, 0x192044, 0x1b2753, 0x24335f, 0x393971],
            j,
        );
    }
    p.pagoda(574, 219, 5, 37, true);
    p.pagoda(73, 221, 2, 71, true);
    for (x, y, r) in [
        (2, 200, 29),
        (35, 211, 17),
        (113, 216, 13),
        (143, 219, 12),
        (498, 218, 14),
        (610, 205, 26),
        (640, 194, 28),
    ] {
        lake::crown(p, x, y, r, sakura, x);
    }
    for x in (0..640).step_by(13) {
        let y = 226 - (hash(x, 94) % 6) as i32;
        p.line(y, x, x + 3, 0xff9552);
    }
    p.water(
        233,
        319,
        &[0x111936, 0x182952, 0x223f72, 0x355b94, 0x7198bf, 0xffeed1],
    );
    for side in [-1, 1] {
        let at = |x| if side == 1 { x } else { 639 - x };
        for (x, y, u, v, r) in [
            (0, 23, 36, 38, 6),
            (36, 38, 77, 28, 4),
            (76, 28, 147, 61, 2),
            (33, 38, 9, 74, 4),
            (9, 74, 76, 96, 2),
            (50, 37, 98, 71, 2),
            (139, 57, 185, 51, 1),
        ] {
            p.stroke((at(x), y), (at(u), v), r, 0x210f32);
        }
        for (i, (x, y, r)) in [
            (6, 24, 28),
            (42, 27, 19),
            (92, 33, 12),
            (112, 46, 12),
            (148, 55, 8),
            (182, 49, 6),
            (21, 69, 14),
            (60, 91, 8),
            (92, 70, 8),
            (9, 96, 9),
        ]
        .into_iter()
        .enumerate()
        {
            lake::crown(p, at(x), y, r, sakura, i as i32 + side * 12);
            for j in 0..13 {
                let a = (hash(i as i32 + side, j) % (r * 4) as u32) as i32 - r * 2;
                let b = (hash(j, i as i32) % (r * 2) as u32) as i32 - r;
                let u = at(x + a);
                let v = y + b;
                if j % 3 == 0 {
                    p.stroke((at(x), y), (u, v), 0, 0x381c45);
                }
                lake::tuft(p, u, v, 2 + j % 4, sakura[2 + (j % 3) as usize], i as i32);
                if j % 2 == 0 {
                    p.oval(u, v - 2, 2, 2, 0xffbdc9);
                    p.line(v - 3, u, u + 1, 0xffeee2);
                }
            }
        }
    }
}
