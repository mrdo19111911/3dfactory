//! Miệng GIẢ cho vùng lưỡi: đầu giả có mốc (`vung_gia`) thêm lưỡi hộp chia 12 lát, răng trên/dưới hộp (răng
//! dưới sau răng trên, chồng 2 mm theo chiều đứng như khớp cắn), nhóm lưới Rang/Luoi, nhóm trọng số hàm
//! (`ORG-teeth.B`, `DEF-tongue`), khớp thái dương (tâm hàm), chuỗi khớp lưỡi. Chỉ biên dịch khi test.
#![cfg(test)]

use crate::kieu::Vec3;
use crate::vung_gia::dau_gia_co_moc;
use xuong_kieu::kieu::{KhopDinh, LoaiBe, NhomLuoi};
use xuong_mat::gia::{DauGia, TAM_DAU};

/// Đầu giả có miệng; `luoi` = đỉnh lưỡi.
pub struct MiengGia {
    pub dau: DauGia,
    pub luoi: Vec<u32>,
}

/// Hộp [lo, hi] chia `lat` lát theo z (mỗi lát 4 đỉnh) + hai nắp; nối vào `d`, `t`. Trả khoảng đỉnh.
fn hop(d: &mut Vec<Vec3>, t: &mut Vec<[u32; 3]>, lo: Vec3, hi: Vec3, lat: usize) -> std::ops::Range<u32> {
    let o = d.len() as u32;
    for k in 0..=lat {
        let z = lo.z + (hi.z - lo.z) * k as f32 / lat as f32;
        d.extend([Vec3::new(lo.x, lo.y, z), Vec3::new(hi.x, lo.y, z), Vec3::new(hi.x, hi.y, z), Vec3::new(lo.x, hi.y, z)]);
    }
    for k in 0..lat as u32 {
        let (a, b) = (o + 4 * k, o + 4 * (k + 1));
        for c in 0..4 {
            let (c0, c1) = (c, (c + 1) % 4);
            t.push([a + c0, a + c1, b + c1]);
            t.push([a + c0, b + c1, b + c0]);
        }
    }
    let cuoi = o + 4 * lat as u32;
    t.extend([[o, o + 2, o + 1], [o, o + 3, o + 2], [cuoi, cuoi + 1, cuoi + 2], [cuoi, cuoi + 2, cuoi + 3]]);
    o..d.len() as u32
}

/// Dựng miệng giả (tất định).
pub fn mieng_gia() -> MiengGia {
    let mut g = dau_gia_co_moc();
    let y = TAM_DAU.y - 0.036;
    let (mut d, mut t) = (std::mem::take(&mut g.nv.dinh), std::mem::take(&mut g.nv.tam));
    let t0 = t.len() as u32;
    hop(&mut d, &mut t, Vec3::new(-0.02, y - 0.001, 0.052), Vec3::new(0.02, y + 0.008, 0.060), 2);
    let duoi = hop(&mut d, &mut t, Vec3::new(-0.02, y - 0.010, 0.047), Vec3::new(0.02, y + 0.001, 0.051), 2);
    let t1 = t.len() as u32;
    let luoi = hop(&mut d, &mut t, Vec3::new(-0.015, y - 0.012, 0.0), Vec3::new(0.015, y - 0.002, 0.046), 12);
    g.nv.nhom.push(NhomLuoi { tam: t0..t1, vat_lieu: 2, loai: LoaiBe::Rang });
    g.nv.nhom.push(NhomLuoi { tam: t1..t.len() as u32, vat_lieu: 3, loai: LoaiBe::Luoi });
    (g.nv.dinh, g.nv.tam) = (d, t);
    let (vd, vl): (Vec<u32>, Vec<u32>) = (duoi.collect(), luoi.collect());
    g.nhom.them("ORG-teeth.B", &vd, &vec![1.0; vd.len()]);
    g.nhom.them("DEF-tongue", &vl, &vec![1.0; vl.len()]);
    let co = KhopDinh::co_dinh;
    for (b, s) in [("L", 1.0), ("R", -1.0)] {
        g.khop.them(&format!("joint_temple.{b}_head"), co(Vec3::new(s * 0.07, TAM_DAU.y, -0.01)));
        g.khop.them(&format!("joint_temple.{b}_tail"), co(Vec3::new(s * 0.07, TAM_DAU.y, -0.01)));
    }
    let chuoi = [("joint_tongue.002_tail", 0.002), ("joint_tongue.001_tail", 0.016), ("joint_tongue_tail", 0.031), ("joint_tongue_head", 0.046)];
    for (ten, z) in chuoi {
        g.khop.them(ten, co(Vec3::new(0.0, y - 0.005, z)));
    }
    for (ten, dy) in [("joint_lip.T.L_head", 0.004), ("joint_lip.B.L_head", -0.004)] {
        if g.khop.tim(ten).is_none() {
            g.khop.them(ten, co(Vec3::new(0.0, y + dy, 0.081)));
        }
    }
    MiengGia { dau: g, luoi: vl }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn mieng_gia_hop_le() {
        let m = mieng_gia();
        assert!(m.dau.nv.kiem().is_ok());
        assert_eq!(m.luoi.len(), 13 * 4);
        assert!(m.dau.khop.tim("joint_tongue_head").is_some());
    }
}
