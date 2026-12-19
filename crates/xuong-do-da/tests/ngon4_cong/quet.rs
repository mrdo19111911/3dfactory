//! Quét ứng viên bằng khoá=giá trị: `N4_KV="nen=1,goc_k=0.3,ram=4;..."`. Mỗi cấu hình bắt đầu từ `GOC_KE2`
//! + ke3 tắt (`nen=2` → `GOC_KE2`, `nen=1` → `GOC_GON`, `nen=0` → `KHUYEN_DUNG`; ke3 tắt), rồi đè các khoá cho trước.
use xuong_phu::ngon::{CauHinhNgon, CauHinhNgon2, CauHinhNgon3};

fn dat(ch3: &mut CauHinhNgon3, k: &str, v: f64) {
    let g2 = |n| CauHinhNgon3 { ngon2: CauHinhNgon2 { ngon: n, ..Default::default() }, ..Default::default() };
    match k {
        "nen" if v == 0.0 => *ch3 = g2(CauHinhNgon::KHUYEN_DUNG),
        "nen" if v == 1.0 => *ch3 = g2(CauHinhNgon::GOC_GON),
        "nen" if v == 2.0 => *ch3 = CauHinhNgon3 { ngon2: CauHinhNgon2::GOC_KE2, ..Default::default() },
        _ => dat2(ch3, k, v),
    }
}

fn dat2(ch3: &mut CauHinhNgon3, k: &str, v: f64) {
    let (n, e) = (&mut ch3.ngon2.ngon, &mut ch3.ngon2.ke2);
    match k {
        "goc_k" => n.goc_k = v,
        "goc_hai_phia" => n.goc_hai_phia = v,
        "k_tran" => n.k_tran = v,
        "rong" => n.rong = v,
        "tran_dai" => n.tran_dai = v,
        "ram" => e.ram = v,
        "ram_goc" => e.ram_goc = v,
        "ram_muot" => e.ram_muot = v as usize,
        _ => crate::quet_ke3::dat(&mut ch3.ke3, k, v),
    }
}

/// Danh sách (tên, cấu hình) từ `N4_KV`; None khi không đặt biến.
pub fn ds() -> Option<Vec<(String, CauHinhNgon3)>> {
    let s = std::env::var("N4_KV").ok()?;
    Some(s.split(';').filter(|x| !x.trim().is_empty()).map(|c| {
        let mut ch = CauHinhNgon3 { ngon2: CauHinhNgon2::GOC_KE2, ..Default::default() };
        for kv in c.split(',') {
            let (k, v) = kv.split_once('=').expect("khoá=giá trị");
            dat(&mut ch, k.trim(), v.trim().parse().expect("số"));
        }
        (c.to_string(), ch)
    }).collect())
}
