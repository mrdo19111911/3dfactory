//! Dữ liệu giả để mọi crate DONG chạy và thử độc lập (DONG-0.3).
//! Khung người que = bản Rust của `bo_xuong/_dong_gia.py`: 23 xương (1 gốc `dat` + 6 trục giữa + 2×8 hai bên),
//! +30 ngón khi `co_ngon` (= 53). Toạ độ Python (z lên, mặt −y) đổi sang glTF bằng phép chung
//! `vang_py/chung.py::C`: (x, y, z) → (x, z, −y). Roll lấy ngẫu nhiên theo hạt (xorshift tự viết, KHÔNG trùng numpy).

use crate::huong::{q_sang_f, sang_f, xoay_nghi};
use crate::kieu::{BoKhung, BoSinhDongTac, ChuyenDong, DongTacRa, LoiDong, MoTaThamSo, TenVrm, ThamSo, M4, Q, V3};
use glam::{DVec4, Quat, Vec3};
use xuong_kieu::kieu::{LoiKieu, LopXuong, Xuong};

/// Một xương của khung giả TRƯỚC khi gắn roll (f64, hệ glTF). `cha` chỉ vào hàng đứng trước.
#[derive(Clone, Debug, PartialEq)]
pub struct HangKhung {
    pub ten: String,
    pub vrm: Option<TenVrm>,
    pub cha: Option<usize>,
    pub dau: V3,
    pub duoi: V3,
}

/// Đổi trục chung Python → glTF.
fn py(x: f64, y: f64, z: f64) -> V3 {
    V3::new(x, z, -y)
}

/// Hàng gốc (tên VRM, tên nguồn, tên VRM cha, đầu, đuôi) — toạ độ HỆ PYTHON, nửa trái + trục giữa.
type HangPy = (String, String, String, [f64; 3], [f64; 3]);

fn ds_than_ben() -> (Vec<HangPy>, Vec<HangPy>) {
    let (s, c) = (40f64.to_radians().sin(), 40f64.to_radians().cos());
    let cong = |a: [f64; 3], k: f64, d: [f64; 3]| [a[0] + k * d[0], a[1] + k * d[1], a[2] + k * d[2]];
    let vai = [0.16, 0.0, 1.42];
    let khuyu = cong(vai, 0.27, [s, 0.0, -c]);
    let co_tay = cong(khuyu, 0.25, [s, -0.03, -c]);
    let ban = cong(co_tay, 0.08, [s, 0.0, -c]);
    let h = |v: &str, n: &str, ch: &str, a, b| (v.to_string(), n.to_string(), ch.to_string(), a, b);
    let giua = vec![
        h("hips", "xuong_chau", "", [0.0, 0.0, 0.93], [0.0, 0.0, 1.03]),
        h("spine", "that_lung", "hips", [0.0, 0.0, 1.03], [0.0, 0.0, 1.18]),
        h("chest", "long_nguc", "spine", [0.0, 0.0, 1.18], [0.0, 0.0, 1.33]),
        h("upperChest", "nguc_tren", "chest", [0.0, 0.0, 1.33], [0.0, 0.0, 1.45]),
        h("neck", "co", "upperChest", [0.0, 0.0, 1.45], [0.0, -0.01, 1.54]),
        h("head", "so", "neck", [0.0, -0.01, 1.54], [0.0, -0.01, 1.70]),
    ];
    let mut ben = vec![
        h("Shoulder", "don", "upperChest", [0.02, 0.0, 1.42], vai),
        h("UpperArm", "canh_tay", "Shoulder", vai, khuyu),
        h("LowerArm", "cang_tay", "UpperArm", khuyu, co_tay),
        h("Hand", "ban_tay", "LowerArm", co_tay, ban),
        h("UpperLeg", "dui", "hips", [0.09, 0.0, 0.90], [0.10, -0.005, 0.49]),
        h("LowerLeg", "ong_chan", "UpperLeg", [0.10, -0.005, 0.49], [0.105, 0.01, 0.08]),
        h("Foot", "ban_chan", "LowerLeg", [0.105, 0.01, 0.08], [0.11, -0.12, 0.015]),
        h("Toes", "ngon_chan", "Foot", [0.11, -0.12, 0.015], [0.11, -0.19, 0.015]),
    ];
    // Ngón (như `_ds_ngon`): ngón cái chìa ra trước, bốn ngón dọc hướng bàn tay; tên VRM ghép ngón + đốt.
    const DOT3: [&str; 3] = ["Proximal", "Intermediate", "Distal"];
    let ngon: [(&str, &str, [&str; 3], f64, f64); 5] = [
        ("Thumb", "cai", ["Metacarpal", "Proximal", "Distal"], -0.030, 0.030),
        ("Index", "tro", DOT3, -0.015, 0.030),
        ("Middle", "giua", DOT3, -0.005, 0.032),
        ("Ring", "nhan", DOT3, 0.005, 0.030),
        ("Little", "ut", DOT3, 0.015, 0.024),
    ];
    let mut ds_ngon = Vec::new();
    for (ten, nguon, dot, lech_y, dai) in ngon {
        let goc = if ten == "Thumb" { cong(co_tay, 0.03, [s, 0.0, -c]) } else { ban };
        let mut p = [goc[0], goc[1] + lech_y, goc[2]];
        let d = if ten == "Thumb" { [s * 0.6, -0.7, -c * 0.6] } else { [s, 0.0, -c] };
        let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let d = [d[0] / n, d[1] / n, d[2] / n];
        let mut cha = "Hand".to_string();
        for (k, t) in dot.iter().enumerate() {
            let v = format!("{ten}{t}");
            let q = cong(p, dai, d);
            ds_ngon.push((v.clone(), format!("ngon_{nguon}_{}", k + 1), cha, p, q));
            (p, cha) = (q, v);
        }
    }
    ben.extend(ds_ngon);
    (giua, ben)
}

/// Các hàng của khung giả (thứ tự, tên, cha, đầu/đuôi f64 glTF) đúng như Python. `bo`: tên VRM bị bỏ —
/// con của xương bị bỏ nối lên tổ tiên gần nhất còn lại (không còn ai → gốc `dat`).
pub fn hang_khung_gia(co_ngon: bool, bo: &[TenVrm]) -> Vec<HangKhung> {
    let (giua, ben) = ds_than_ben();
    // (vrm, nguồn, vrm cha, đầu, đuôi) — đã đổi trục; bên phải = đối xứng qua x = 0 (cả hai hệ giữ x).
    let mut hang: Vec<(Option<TenVrm>, String, Option<TenVrm>, V3, V3)> =
        vec![(None, "dat".into(), None, V3::ZERO, py(0.07, 0.03, 0.08))];
    let tv = |s: &str| TenVrm::tu_ten(s);
    for (v, n, c, a, b) in &giua {
        hang.push((tv(v), n.clone(), tv(c), py(a[0], a[1], a[2]), py(b[0], b[1], b[2])));
    }
    for (ben_ten, hau, dau) in [("left", "_T", 1.0), ("right", "_P", -1.0)] {
        let so = if co_ngon { ben.len() } else { 8 };
        for (v, n, c, a, b) in &ben[..so] {
            let cha = if c == "hips" || c == "upperChest" { tv(c) } else { tv(&format!("{ben_ten}{c}")) };
            let vrm = tv(&format!("{ben_ten}{v}"));
            hang.push((vrm, format!("{n}{hau}"), cha, py(dau * a[0], a[1], a[2]), py(dau * b[0], b[1], b[2])));
        }
    }
    let cha_goc: Vec<(TenVrm, Option<TenVrm>)> = hang.iter().filter_map(|h| h.0.map(|v| (v, h.2))).collect();
    hang.retain(|h| h.0.map_or(true, |v| !bo.contains(&v)));
    let mut ra: Vec<HangKhung> = Vec::with_capacity(hang.len());
    for (v, n, c, a, b) in hang {
        let mut c = c;
        while let Some(ct) = c {
            if ra.iter().any(|h| h.vrm == Some(ct)) {
                break;
            }
            c = cha_goc.iter().find(|(x, _)| *x == ct).and_then(|(_, p)| *p);
        }
        let cha = match (v, c) {
            (None, _) => None,
            (Some(_), None) => Some(0),
            (Some(_), Some(ct)) => ra.iter().position(|h| h.vrm == Some(ct)),
        };
        ra.push(HangKhung { ten: n, vrm: v, cha, dau: a, duoi: b });
    }
    ra
}

/// `n` trục phụ (roll) đơn vị ngẫu nhiên theo `hat` — xorshift64 sau trộn splitmix64 (hạt 0 vẫn ngẫu nhiên,
/// như Python `default_rng(0)`). Cùng hạt → cùng kết quả.
pub fn truc_phu_ngau_nhien(hat: u64, n: usize) -> Vec<V3> {
    let mut z = hat.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let mut s = (z ^ (z >> 31)) | 1;
    let mut so = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    (0..n)
        .map(|_| loop {
            let v = V3::new(so(), so(), so());
            if (0.05..=1.0).contains(&v.length()) {
                break v.normalize();
            }
        })
        .collect()
}

/// Ma trận nghỉ f64 (như `khung_xuong_tu_dau_duoi` Python sau đổi trục): gốc = đầu, Y = đầu→đuôi,
/// Z = phần của `truc_phu` ⟂ Y, X = Y × Z. Trục phụ trùng hướng → +X (|Y.x| < 0,9) hoặc +Y glTF.
pub fn nghi_tu_dau_duoi_d(dau: V3, duoi: V3, truc_phu: V3) -> Result<M4, LoiKieu> {
    let y = duoi - dau;
    let n = y.length();
    if !(n >= 1e-9) {
        return Err(LoiKieu::DoDaiKhong(format!("xương đầu {dau} → đuôi {duoi}")));
    }
    let y = y / n;
    let mut z = truc_phu - truc_phu.dot(y) * y;
    if z.length() < 1e-6 {
        let khac = if y.x.abs() < 0.9 { V3::X } else { V3::Y };
        z = khac - khac.dot(y) * y;
    }
    let z = z.normalize();
    Ok(M4::from_cols(y.cross(z).extend(0.0), y.extend(0.0), z.extend(0.0), DVec4::new(dau.x, dau.y, dau.z, 1.0)))
}

/// Dựng `BoKhung` từ dữ liệu thô (f64, ép f32 ở đây): tên, cha, ma trận nghỉ, độ dài, cặp (TenVrm, chỉ số).
/// Dùng cho test golden (nạp `khung_gia.npz`). `ten_vrm` được xếp theo thứ tự bảng VRM.
pub fn khung_tu_nghi(
    ten: &[String],
    cha: &[Option<usize>],
    nghi: &[M4],
    dai: &[f64],
    ten_vrm: &[(TenVrm, usize)],
) -> Result<BoKhung, LoiKieu> {
    let xuong = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: cha[i], nghi: nghi[i].as_mat4(), dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    let mut tv = ten_vrm.to_vec();
    tv.sort();
    BoKhung::moi(xuong, tv)
}

/// Dựng `BoKhung` từ các hàng (đầu, đuôi) + trục phụ từng xương (roll). `truc_phu.len() == hang.len()`.
pub fn khung_tu_hang(hang: &[HangKhung], truc_phu: &[V3]) -> Result<BoKhung, LoiKieu> {
    let nghi = hang.iter().zip(truc_phu).map(|(h, p)| nghi_tu_dau_duoi_d(h.dau, h.duoi, *p)).collect::<Result<Vec<_>, _>>()?;
    let ten: Vec<String> = hang.iter().map(|h| h.ten.clone()).collect();
    let cha: Vec<Option<usize>> = hang.iter().map(|h| h.cha).collect();
    let dai: Vec<f64> = hang.iter().map(|h| (h.duoi - h.dau).length()).collect();
    let tv: Vec<(TenVrm, usize)> = hang.iter().enumerate().filter_map(|(i, h)| h.vrm.map(|v| (v, i))).collect();
    khung_tu_nghi(&ten, &cha, &nghi, &dai, &tv)
}

/// Khung người giả (23 xương, 53 khi `co_ngon`; trừ `bo`). `hat`: hạt roll ngẫu nhiên — đổi hạt chỉ đổi roll,
/// đầu/đuôi mọi xương giữ nguyên.
pub fn khung_gia(hat: u64, co_ngon: bool, bo: &[TenVrm]) -> BoKhung {
    let hang = hang_khung_gia(co_ngon, bo);
    khung_tu_hang(&hang, &truc_phu_ngau_nhien(hat, hang.len())).expect("khung giả luôn hợp lệ")
}

/// Chuyển động đứng nghỉ giả `so_khung` khung (toàn đơn vị), lặp kín.
pub fn chuyen_dong_nghi_gia(k: &BoKhung, so_khung: usize, fps: f64) -> ChuyenDong {
    ChuyenDong::nghi(k, so_khung, fps as f32, "nghi_gia")
}

/// Độ lệch cục bộ làm xương `i` (cha ĐỨNG NGHỈ) xoay thêm `r_tg` trong hệ thế giới: q = R0⁻¹ · r_tg · R0.
pub fn delta_tu_xoay_tg_nghi(k: &BoKhung, i: usize, r_tg: Q) -> Quat {
    let r0 = Q::from_mat3(&xoay_nghi(k, i)).normalize();
    q_sang_f((r0.inverse() * r_tg * r0).normalize())
}

/// Tịnh tiến cục bộ (hệ cha lúc nghỉ; gốc: thế giới) dời xương `i` thêm `d` thế giới khi cha đứng nghỉ.
pub fn tinh_tien_tu_doi_tg_nghi(k: &BoKhung, i: usize, d: V3) -> Vec3 {
    match k.xuong[i].cha {
        Some(c) => sang_f(xoay_nghi(k, c).transpose() * d),
        None => sang_f(d),
    }
}

/// Nghiệm giải tích của con lắc: góc (rad) ở khung `f` = A·sin(2π·tần_số·f/fps).
pub fn goc_con_lac(bien_do: f64, tan_so_hz: f64, f: usize, fps: f64) -> f64 {
    bien_do * (std::f64::consts::TAU * tan_so_hz * f as f64 / fps).sin()
}

/// Con lắc một xương: xương `i` xoay quanh trục X CỤC BỘ (⟂ hướng xương) góc `goc_con_lac`; mọi xương khác
/// nghỉ ⇒ hướng thế giới của xương lệch nghỉ đúng |góc|. Không lặp kín.
pub fn con_lac_gia(k: &BoKhung, i: usize, bien_do: f64, tan_so_hz: f64, so_khung: usize, fps: f64) -> ChuyenDong {
    let mut cd = ChuyenDong::nghi(k, so_khung, fps as f32, "con_lac_gia");
    cd.lap = false;
    for f in 0..so_khung {
        let o = cd.o(f, i);
        cd.xoay[o] = q_sang_f(Q::from_axis_angle(V3::X, goc_con_lac(bien_do, tan_so_hz, f, fps)));
    }
    cd
}

/// Bộ sinh giả: luôn trả đứng nghỉ `so_khung` khung, không khoảng chạm.
#[derive(Clone, Copy, Debug, Default)]
pub struct DongTacGia;

const THAM_SO_GIA: &[MoTaThamSo] =
    &[MoTaThamSo { ten: "so_khung", nho: 1.0, lon: 600.0, mac_dinh: 30.0, don_vi: "khung" }];

impl BoSinhDongTac for DongTacGia {
    fn ten(&self) -> &'static str {
        "gia"
    }
    fn tham_so(&self) -> &'static [MoTaThamSo] {
        THAM_SO_GIA
    }
    fn xuong_can(&self) -> &'static [TenVrm] {
        &[TenVrm::Hips]
    }
    fn sinh(&self, khung: &BoKhung, ts: &ThamSo) -> Result<DongTacRa, LoiDong> {
        ts.kiem(THAM_SO_GIA)?;
        let n = ts.lay(&THAM_SO_GIA[0]).round() as usize;
        Ok(DongTacRa { cd: chuyen_dong_nghi_gia(khung, n, ts.fps), cham: Vec::new(), moc: Vec::new() })
    }
}
