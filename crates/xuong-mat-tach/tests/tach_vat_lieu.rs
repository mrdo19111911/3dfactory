//! MAT-3.1 vòng 2: tách theo VẬT LIỆU THẬT (`vang/mat/vat_lieu_mat.npz`, material_index của char.blend).
//! Đáp án tự dựng độc lập trong test: đỉnh lấy loại vật liệu ưu tiên cao nhất (Mat > Rang > Luoi > Loi > Da),
//! răng chia trên/dưới theo trọng số teeth.T/B, mắt so golden NGUỒN.

mod chung;

use std::collections::BTreeMap;
use xuong_kieu::kieu::LoaiBe;
use xuong_mat_tach::tach::tach;
use xuong_mat_tach::tach_dinh::thanh_phan;

fn hang(l: LoaiBe) -> u8 {
    [LoaiBe::Da, LoaiBe::Loi, LoaiBe::Luoi, LoaiBe::Rang, LoaiBe::Mat].iter().position(|&x| x == l).unwrap() as u8
}

#[test]
fn tach_theo_vat_lieu_that() {
    let Some(d) = chung::nap() else { return };
    let Some((nv, hv, loai)) = chung::nap_vat_lieu(&d) else { return };
    let n = nv.dinh.len();
    let k = tach(&nv, &d.nhom).unwrap();
    // Đáp án đỉnh.
    let mut best = vec![LoaiBe::Da; n];
    for (t, tg) in d.nv.tam.iter().enumerate() {
        tg.iter().for_each(|&i| if hang(loai[t]) > hang(best[i as usize]) { best[i as usize] = loai[t] });
    }
    let w = |ten: &str| {
        let mut a = vec![0f32; n];
        let (dd, ww) = d.nhom.nhom(ten).unwrap();
        dd.iter().zip(ww).for_each(|(&i, &x)| a[i as usize] = x);
        a
    };
    let (tt, tb) = (w("ORG-teeth.T"), w("ORG-teeth.B"));
    let tap = |f: &dyn Fn(usize) -> bool| (0..n as u32).filter(|&i| f(i as usize)).collect::<Vec<u32>>();
    let mut can: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for (s, ten) in d.ten_manh.iter().enumerate().filter(|(_, t)| t.contains("mat")) {
        can.insert(ten, tap(&|i| d.manh_dinh[i] == s));
    }
    can.insert("rang_tren", tap(&|i| best[i] == LoaiBe::Rang && tt[i] > tb[i]));
    can.insert("rang_duoi", tap(&|i| best[i] == LoaiBe::Rang && tt[i] < tb[i]));
    can.insert("luoi", tap(&|i| best[i] == LoaiBe::Luoi));
    can.insert("loi", tap(&|i| best[i] == LoaiBe::Loi));
    can.insert("da", tap(&|i| best[i] == LoaiBe::Da));
    println!("| mảnh | đỉnh | tam thuần | tam nối giữ |");
    for m in &k.manh {
        println!("| {} | {} | {} | {} |", m.ten, m.dinh_goc.len(), m.tam.len(), m.tam_noi.len());
        assert_eq!(&m.dinh_goc, can.get(m.ten.as_str()).unwrap(), "mảnh {}", m.ten);
    }
    assert_eq!(k.manh.len(), 9, "đủ 9 mảnh (4 mắt, 2 răng, lưỡi, lợi+túi miệng, da)");
    // Lợi ⊂ đỉnh ô 4 (ranh với răng/lưỡi về răng/lưỡi theo ưu tiên).
    let o4: std::collections::BTreeSet<u32> = (0..loai.len()).filter(|&t| loai[t] == LoaiBe::Loi).flat_map(|t| d.nv.tam[t]).collect();
    let loi = &k.tim("loi").unwrap().dinh_goc;
    assert!(loi.iter().all(|i| o4.contains(i)));
    println!("lợi {} / {} đỉnh ô 4 (còn lại nằm trên ranh với răng/lưỡi)", loi.len(), o4.len());
    // Bảo toàn + tam giác.
    assert_eq!(k.tong_dinh(), n);
    assert_eq!(k.tong_tam(), nv.tam.len());
    let chu = k.chu_tam();
    let mut lech_loai = 0;
    for (t, c) in chu.iter().enumerate() {
        let m = &k.manh[c.expect("tam không chủ") as usize];
        lech_loai += usize::from(m.loai != loai[hv[t]]);
    }
    for m in &k.manh {
        for (t, &g) in m.tam.iter().zip(&m.tam_goc) {
            assert_eq!(t.map(|i| m.dinh_goc[i as usize]), nv.tam[g as usize]);
        }
    }
    assert_eq!(lech_loai, 0, "chủ tam giác cùng loại vật liệu với tam giác");
    // Khứ hồi.
    let nguoc = k.anh_xa_nguoc();
    for (g, x) in nguoc.iter().enumerate() {
        let (m, c) = x.expect("đỉnh không có mảnh");
        assert_eq!(k.manh[m as usize].dinh_goc[c as usize] as usize, g);
    }
    // Đảo da (ghi chú người kiểm vòng 1): đếm khối liên thông của mảnh da theo tam thuần.
    let da = k.tim("da").unwrap();
    let mut khoi = thanh_phan(da.dinh_goc.len(), &da.tam);
    khoi.sort_unstable();
    khoi.dedup();
    println!("tổng đỉnh {} / tam {} / tam nối {} / khối da {}", k.tong_dinh(), k.tong_tam(), k.tong_tam_noi(), khoi.len());
}
