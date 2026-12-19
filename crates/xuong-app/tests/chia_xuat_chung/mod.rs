//! Hàm dùng chung của `chia_xuat.rs` và `chia_xuat_vua4.rs`: nhân vật thử nhiều nguồn + mức Tách của test.
use std::collections::BTreeMap;
use xuong_app::kieu::NguongTach;
use xuong_app::tach::tham_so_tach;
use xuong_chia::ThamSo;
use xuong_kieu::kieu::{Da, Hinh, LoaiBe, NhanVat, NhomLuoi, Vec2, Vec3};

/// Ống trục y (tâm `tam`, bán kính r, đáy y0, `vong` + 1 đỉnh mỗi vòng do đường may UV): (đỉnh, uv, pháp tuyến, tam giác).
pub fn ong(tam: Vec3, r: f32, y0: f32, vong: u32, doc: u32, dau: u32) -> (Vec<Vec3>, Vec<Vec2>, Vec<Vec3>, Vec<[u32; 3]>) {
    let (mut d, mut uv, mut p, mut t) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for j in 0..doc {
        for i in 0..=vong {
            let a = std::f32::consts::TAU * i as f32 / vong as f32;
            d.push(tam + Vec3::new(r * a.cos(), y0 + 0.04 * j as f32, r * a.sin()));
            uv.push(Vec2::new(i as f32 / vong as f32, j as f32 / doc as f32));
            p.push(Vec3::new(a.cos(), 0.0, a.sin()));
        }
    }
    let c = vong + 1;
    for j in 0..doc - 1 {
        for i in 0..vong {
            let (a, b, e, f) = (j * c + i, j * c + i + 1, (j + 1) * c + i, (j + 1) * c + i + 1);
            t.extend([[a, e, b], [b, e, f]].map(|m| m.map(|x| x + dau)));
        }
    }
    (d, uv, p, t)
}

/// Nhân vật thử: thân ống (Da | Mat | Da), hai ống vải (Vai), một ống tóc (Toc); da 2 xương/đỉnh, 4 nút gạt.
pub fn nhan_vat_thu() -> NhanVat {
    let khung = xuong_vrm::gia::khung_gia_a();
    let mut nv = NhanVat { ten: "thu_chia".into(), khung, ..NhanVat::default() };
    let (mut uv, mut phap, mut da) = (Vec::new(), Vec::new(), Da { con_tro: vec![0], ..Da::default() });
    let phan = [(Vec3::ZERO, 0.1, 0.0, 10), (Vec3::ZERO, 0.12, 0.1, 4), (Vec3::new(0.3, 0.0, 0.0), 0.06, 0.0, 6), (Vec3::new(0.0, 0.4, 0.0), 0.08, 0.0, 3)];
    let mut khoang = Vec::new();
    for (k, &(tam, r, y0, doc)) in phan.iter().enumerate() {
        let (d, u, p, t) = ong(tam, r, y0, 14, doc, nv.dinh.len() as u32);
        for (i, _) in d.iter().enumerate() {
            if k == 3 && i % 5 == 0 {
                da.con_tro.push(da.xuong.len() as u32); // tóc: vài đỉnh đứng yên
                continue;
            }
            let w = 0.5 + 0.4 * (i as f32 / d.len() as f32);
            da.xuong.extend([(i % 3) as u32, 3 + (k as u32)]);
            da.trong_so.extend([w, 1.0 - w]);
            let n = da.xuong.len();
            if da.trong_so[n - 1] > da.trong_so[n - 2] {
                da.xuong.swap(n - 1, n - 2);
                da.trong_so.swap(n - 1, n - 2);
            }
            da.con_tro.push(n as u32);
        }
        khoang.push((nv.tam.len() as u32, nv.tam.len() as u32 + t.len() as u32));
        nv.dinh.extend(d);
        uv.extend(u);
        phap.extend(p);
        nv.tam.extend(t);
    }
    let than = khoang[0];
    let giua = than.0 + 14 * 2 * 4; // vòng 4..6 của thân là "mắt"
    let nhom = |tam: std::ops::Range<u32>, vat_lieu, loai| NhomLuoi { tam, vat_lieu, loai };
    nv.nhom = vec![
        nhom(than.0..giua, 0, LoaiBe::Da),
        nhom(giua..giua + 14 * 2 * 2, 1, LoaiBe::Mat),
        nhom(giua + 14 * 2 * 2..than.1, 2, LoaiBe::Da),
        nhom(khoang[1].0..khoang[1].1, 3, LoaiBe::Vai),
        nhom(khoang[2].0..khoang[2].1, 4, LoaiBe::Vai),
        nhom(khoang[3].0..khoang[3].1, 5, LoaiBe::Toc),
    ];
    let phong = |chon: &dyn Fn(usize) -> bool| -> (Vec<u32>, Vec<Vec3>) {
        let cs: Vec<u32> = (0..nv.dinh.len()).filter(|&i| chon(i)).map(|i| i as u32).collect();
        let d = cs.iter().map(|&i| phap[i as usize] * 0.01).collect();
        (cs, d)
    };
    let (n_than, n_vai) = (15 * 10, 15 * 10 + 15 * 4);
    let (a, b) = phong(&|i| i < n_than && i % 3 == 0);
    let (c, d) = phong(&|i| (n_than..n_vai).contains(&i));
    nv.hinh = vec![
        Hinh { ten: "eyeBlinkLeft".into(), chi_so: a, delta: b },
        Hinh { ten: "rong".into(), ..Hinh::default() },
        Hinh { ten: "vai_phong".into(), chi_so: c, delta: d },
        Hinh { ten: "khong".into(), chi_so: vec![1, 2], delta: vec![Vec3::ZERO; 2] },
        nhieu_nguon(&nv.dinh, &phap),
    ];
    (nv.uv, nv.phap, nv.da) = (Some(uv), Some(phap), Some(da));
    nv.ghi_chu = BTreeMap::from([("nguon".to_string(), "thu".to_string())]);
    nv.kiem().expect("nhân vật thử hợp lệ");
    nv
}

/// Nút gạt chạm CẢ ba nguồn (thân, vải 1, vải 2; 246 đỉnh đầu), delta khác nhau theo đỉnh (không chỉ dọc pháp tuyến).
pub fn nhieu_nguon(dinh: &[Vec3], phap: &[Vec3]) -> Hinh {
    let chi_so: Vec<u32> = (0..246u32).filter(|i| i % 7 == 0).collect();
    let delta = chi_so.iter().map(|&i| phap[i as usize] * 0.02 + Vec3::new(0.003 * (i % 5) as f32, -0.004 * (i % 3) as f32, dinh[i as usize].y * 0.01)).collect();
    Hinh { ten: "nhieu_nguon".into(), chi_so, delta }
}

/// Mức Tách của test (qua đúng hàm ánh xạ của app): cạnh 20 mm, góc 15°.
pub fn ts() -> ThamSo {
    tham_so_tach(NguongTach { canh_mm: 20.0, goc_do: 15.0 })
}
