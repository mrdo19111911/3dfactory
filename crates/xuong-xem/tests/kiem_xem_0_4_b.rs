//! Kiểm độc lập XEM-0.4 (người kiểm, không phải tác giả) — phần B: lỗi 3 (fuzz lật byte / cắt cụt, file thật),
//! lỗi 4 (tên nút gạt), lỗi 5 (bề rộng bảng egui không cửa sổ). Bộ dựng GLB RIÊNG (chép gọn từ phần A).
use glam::{Mat4, Vec3};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use xuong_xem::bang::{cai_phong_chu, ve_bang_trong, ThongTin, TrangThai};
use xuong_xem::da::gan_da;
use xuong_xem::doc::doc_glb;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::{LuoiRa, NhanVat};

const MM: &str = r#","min":[-100,-100,-100],"max":[100,100,100]"#;
const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

#[derive(Default)]
struct G {
    bin: Vec<u8>,
    views: Vec<String>,
    accs: Vec<String>,
}

fn byte<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> Vec<u8> {
    v.iter().flat_map(|&x| f(x)).collect()
}

impl G {
    fn view(&mut self, b: &[u8]) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        self.views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#, self.bin.len(), b.len()));
        self.bin.extend_from_slice(b);
        self.views.len() - 1
    }
    fn acc(&mut self, j: String) -> usize {
        self.accs.push(j);
        self.accs.len() - 1
    }
    fn f(&mut self, v: &[f32], kieu: &str, n: usize, them: &str) -> usize {
        let vi = self.view(&byte(v, f32::to_le_bytes));
        self.acc(format!(r#"{{"bufferView":{vi},"componentType":5126,"count":{n},"type":"{kieu}"{them}}}"#))
    }
    fn u16(&mut self, v: &[u16], kieu: &str, n: usize) -> usize {
        let vi = self.view(&byte(v, u16::to_le_bytes));
        self.acc(format!(r#"{{"bufferView":{vi},"componentType":5123,"count":{n},"type":"{kieu}"}}"#))
    }
    fn glb(&self, than: &str) -> Vec<u8> {
        let mut bin = self.bin.clone();
        while bin.len() % 4 != 0 {
            bin.push(0);
        }
        let j = format!(
            r#"{{"asset":{{"version":"2.0"}},{than},"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,
            bin.len(), self.views.join(","), self.accs.join(",")
        );
        let mut j = j.into_bytes();
        while j.len() % 4 != 0 {
            j.push(b' ');
        }
        let mut r = b"glTF".to_vec();
        for x in [2u32, (28 + j.len() + bin.len()) as u32, j.len() as u32] {
            r.extend_from_slice(&x.to_le_bytes());
        }
        r.extend_from_slice(b"JSON");
        r.extend_from_slice(&j);
        r.extend_from_slice(&(bin.len() as u32).to_le_bytes());
        r.extend_from_slice(b"BIN\0");
        r.extend_from_slice(&bin);
        r
    }
}

fn doc(ten: &str, b: &[u8]) -> Result<Result<NhanVat, String>, ()> {
    let p = std::env::temp_dir().join(format!("kx04b_{ten}_{}.glb", std::process::id()));
    std::fs::write(&p, b).unwrap();
    let kq = catch_unwind(AssertUnwindSafe(|| doc_glb(&p))).map_err(|_| ());
    let _ = std::fs::remove_file(&p);
    kq
}

/// GLB nhỏ đủ thứ: skin 2 xương + IBM, chỉ số, nút gạt thưa (không nền), hoạt ảnh xoay + weights.
fn glb_goc() -> Vec<u8> {
    let mut g = G::default();
    let p = g.f(&[0., 0., 0., 1., 0., 0., 0., 1., 0., 1., 1., 0.], "VEC3", 4, MM);
    let i = g.u16(&[0, 1, 2, 2, 1, 3], "SCALAR", 6);
    let j = g.u16(&[0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0], "VEC4", 4);
    let w = g.f(&[1., 0., 0., 0., 1., 0., 0., 0., 0.5, 0.5, 0., 0., 1., 0., 0., 0.], "VEC4", 4, "");
    let ibm: Vec<f32> = [Mat4::IDENTITY, Mat4::from_translation(Vec3::new(0., -1., 0.))].iter().flat_map(|m| m.to_cols_array()).collect();
    let ibm = g.f(&ibm, "MAT4", 2, "");
    let (sv, svv) = (g.view(&byte(&[3u16], u16::to_le_bytes)), g.view(&byte(&[0f32, 0.5, 0.], f32::to_le_bytes)));
    let mt = g.acc(format!(
        r#"{{"componentType":5126,"count":4,"type":"VEC3"{MM},"sparse":{{"count":1,"indices":{{"bufferView":{sv},"componentType":5123}},"values":{{"bufferView":{svv}}}}}}}"#
    ));
    let t = g.f(&[0., 0.5, 1.], "SCALAR", 3, r#","min":[0],"max":[1]"#);
    let r = g.f(&[0., 0., 0., 1., 0., 0., 0.383, 0.924, 0., 0., 0., 1.], "VEC4", 3, "");
    let wt = g.f(&[0., 1., 0.], "SCALAR", 3, "");
    g.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,2]}}],"nodes":[{{"name":"goc","children":[1]}},{{"name":"con","translation":[0,1,0]}},
{{"name":"luoi","mesh":0,"skin":0}}],"skins":[{{"joints":[0,1],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"extras":{{"targetNames":["cuoi"]}},"primitives":[{{"indices":{i},"attributes":{{"POSITION":{p},"JOINTS_0":{j},"WEIGHTS_0":{w}}},"targets":[{{"POSITION":{mt}}}]}}]}}],
"animations":[{{"samplers":[{{"input":{t},"output":{r}}},{{"input":{t},"output":{wt}}}],
"channels":[{{"sampler":0,"target":{{"node":1,"path":"rotation"}}}},{{"sampler":1,"target":{{"node":2,"path":"weights"}}}}]}}]"#
    ))
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % k as u64) as usize
    }
}

/// Đọc trong catch_unwind; đọc được thì gắn da + lấy mẫu hoạt ảnh (cũng trong catch_unwind). true = có panic.
fn co_panic(ten: &str, b: &[u8], dem: &mut [usize; 2]) -> bool {
    match doc(ten, b) {
        Err(()) => true,
        Ok(Err(_)) => {
            dem[1] += 1;
            false
        }
        Ok(Ok(nv)) => {
            dem[0] += 1;
            catch_unwind(AssertUnwindSafe(|| {
                let mut tt = nv.tu_the_nghi();
                if let Some(h) = nv.hoat_anh.first() {
                    lay_mau(&nv, h, 0.37, &mut tt);
                }
                gan_da(&nv, &tt, &mut LuoiRa::default());
            }))
            .is_err()
        }
    }
}

#[test]
fn l3_fuzz_lat_byte_cat_cut_va_file_that() {
    let goc = glb_goc();
    let nv = doc("goc", &goc).unwrap().expect("bản gốc phải đọc được");
    assert_eq!((nv.dinh.len(), nv.xuong.len(), nv.hinh[0].chi_so.clone()), (4, 2, vec![3]));
    let dai_json = u32::from_le_bytes(goc[12..16].try_into().unwrap()) as usize;
    let (dau_bin, mut g, mut panic, mut dem) = (28 + dai_json, Rng(0x9E37_79B9_7F4A_7C15), vec![], [0usize; 2]);
    for lan in 0..110 {
        let mut b = goc.clone();
        let kieu = if lan < 40 { "so" } else if lan < 75 { "json" } else { "bin" };
        for _ in 0..1 + g.n(3) {
            match kieu {
                // đổi một chữ số trong JSON thành chữ số khác: JSON vẫn hợp lệ nhưng chỉ số/count/offset sai
                "so" => {
                    let so: Vec<usize> = (20..20 + dai_json).filter(|&k| b[k].is_ascii_digit()).collect();
                    let k = so[g.n(so.len())];
                    b[k] = b'0' + g.n(10) as u8;
                }
                "json" => b[20 + g.n(dai_json)] = g.n(256) as u8,
                _ => b[dau_bin + g.n(goc.len() - dau_bin)] = g.n(256) as u8,
            }
        }
        if co_panic(&format!("{kieu}_{lan}"), &b, &mut dem) {
            panic.push(format!("{kieu}_{lan}"));
        }
    }
    for k in 1..=10 {
        if co_panic(&format!("cat_{k}"), &goc[..goc.len() * k / 11], &mut dem) {
            panic.push(format!("cat_{k}"));
        }
    }
    println!("[L3-fuzz] 110 bản lật byte + 10 bản cắt cụt: {} Ok, {} Err, {} panic {panic:?}", dem[0], dem[1], panic.len());
    assert!(panic.is_empty(), "panic ở {panic:?}");
    if Path::new(NGUOI).exists() {
        let nv = doc_glb(Path::new(NGUOI)).expect("file thật đọc được");
        println!("[L3-that] đỉnh {} xương {} nút gạt {} hoạt ảnh {}", nv.dinh.len(), nv.xuong.len(), nv.hinh.len(), nv.hoat_anh.len());
        // File đã được sinh lại lúc 14:26 với 54 xương chính + 120 xương phụ (nguoi_khung.json) → 174, không còn 110.
        assert_eq!((nv.dinh.len(), nv.xuong.len()), (36_030, 174));
    }
}

// ---------------- Lỗi 4 ----------------
/// Hai mesh, mỗi mesh một tam giác + một nút gạt dời đỉnh 2; `ten_mesh` (None = không tên), `ten_gat` (targetNames).
fn glb_hai(ten_mesh: [Option<&str>; 2], ten_gat: [Option<&str>; 2]) -> Vec<u8> {
    let mut g = G::default();
    let p = g.f(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], "VEC3", 3, MM);
    let d = g.f(&[0., 0., 0., 0., 0., 0., 0., 0., 0.3], "VEC3", 3, MM);
    let m: Vec<String> = (0..2)
        .map(|k| {
            let ten = ten_mesh[k].map_or(String::new(), |t| format!(r#""name":"{t}","#));
            let ex = ten_gat[k].map_or(String::new(), |t| format!(r#""extras":{{"targetNames":["{t}"]}},"#));
            format!(r#"{{{ten}{ex}"primitives":[{{"attributes":{{"POSITION":{p}}},"targets":[{{"POSITION":{d}}}]}}]}}"#)
        })
        .collect();
    g.glb(&format!(r#""scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"mesh":0}},{{"mesh":1}}],"meshes":[{}]"#, m.join(",")))
}

#[test]
fn l4_ten_nut_gat() {
    chay_l4(&CA_L4[..5]);
}

#[test]
fn l4_ten_mesh_trung_ten_mac_dinh() {
    chay_l4(&CA_L4[5..]);
}

type CaL4 = (&'static str, [Option<&'static str>; 2], [Option<&'static str>; 2], usize);
const CA_L4: [CaL4; 6] = [
    ("khong_ten_ca_hai", [None, None], [None, None], 2),
    ("mesh_co_ten_khac", [Some("a"), Some("b")], [None, None], 2),
    ("mesh_trung_ten", [Some("mat"), Some("mat")], [None, None], 2),
    ("gat_cung_ten", [Some("a"), None], [Some("cuoi"), Some("cuoi")], 1),
    ("gat_khac_ten", [None, None], [Some("x"), Some("y")], 2),
    ("mesh_ten_trung_ten_mac_dinh", [Some("luoi_1"), None], [None, None], 2),
];

fn chay_l4(ca: &[CaL4]) {
    let mut sai = vec![];
    for &(ten, tm, tg, so) in ca {
        let nv = doc(ten, &glb_hai(tm, tg)).unwrap().expect("đọc được");
        let ds: Vec<(String, Vec<u32>)> = nv.hinh.iter().map(|h| (h.ten.clone(), h.chi_so.clone())).collect();
        println!("[L4] {ten}: {ds:?}");
        let chi_so: Vec<u32> = nv.hinh.iter().flat_map(|h| h.chi_so.clone()).collect();
        assert_eq!(chi_so.len(), 2, "{ten}: mỗi mesh dời đúng đỉnh 2");
        if nv.hinh.len() != so {
            sai.push(ten);
        }
    }
    assert!(sai.is_empty(), "số nút gạt sai ở {sai:?}");
}

// ---------------- Lỗi 5 ----------------
/// Chạy bảng `so` khung trong một Context; trả (bề rộng sau khung 3, 10, 60) và lề tràn lớn nhất (điểm) của hình vẽ.
fn do_bang(nv: &NhanVat, (rong, cao): (f32, f32), chon: Option<usize>) -> ([f32; 3], f32) {
    let ctx = egui::Context::default();
    cai_phong_chu(&ctx);
    let mut tt = TrangThai::moi(nv);
    tt.xuong_chon = chon;
    let tin = ThongTin { tep: "nguoi_khung.glb".into(), trang_thai: "đã nạp (lần 1)".into(), ms_gan_da: 0.89, xuong_moi_dinh: 8, hinh_hien: vec![] };
    let (mut ra, mut tran, mut w) = ([0.0f32; 3], f32::NEG_INFINITY, 0.0);
    for k in 1..=60 {
        let vao = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(rong, cao))), ..Default::default() };
        let mut out = ctx.run_ui(vao, |ui| {
            ve_bang_trong(ui, nv, &mut tt, &tin);
            w = ui.available_rect_before_wrap().min.x;
        });
        out.textures_delta.clear();
        tt.giay = (tt.giay + 1.0 / 60.0) % nv.hoat_anh.first().map_or(1.0, |h| h.dai_giay().max(1e-3));
        if let Some(i) = [3, 10, 60].iter().position(|&x| x == k) {
            ra[i] = w;
            for s in &out.shapes {
                let b = s.shape.visual_bounding_rect();
                if b.is_finite() && s.clip_rect.min.x < w - 1.0 {
                    tran = tran.max(b.max.x - w);
                }
            }
        }
    }
    (ra, tran)
}

#[test]
fn l5_be_rong_bang() {
    let mut ds: Vec<(&str, NhanVat)> = vec![("gia", xuong_xem::gia::nhan_vat_gia(8, 5))];
    if Path::new(NGUOI).exists() {
        ds.push(("nguoi_khung", doc_glb(Path::new(NGUOI)).unwrap()));
    }
    let mut loi = vec![];
    for (ten, nv) in &ds {
        assert!(!nv.hoat_anh.is_empty() && !nv.xuong.is_empty() && !nv.hinh.is_empty());
        for cs in [(1280.0, 800.0), (800.0, 600.0)] {
            for chon in [None, Some(1)] {
                let (r, tran) = do_bang(nv, cs, chon);
                println!("[L5] {ten} {cs:?} chọn {chon:?}: rộng sau 3/10/60 khung = {:.1}/{:.1}/{:.1}; hình vẽ vượt mép bảng {tran:.1} điểm", r[0], r[1], r[2]);
                if r[0] < 200.0 || r.iter().any(|&x| x > 320.0) || r[2] > r[0] + 0.5 || r[1] > r[0] + 0.5 {
                    loi.push(format!("{ten} {cs:?} {chon:?}: {r:?}"));
                }
                if *ten == "gia" && tran > 2.0 {
                    loi.push(format!("{ten} {cs:?} {chon:?}: tràn {tran}"));
                }
            }
        }
    }
    assert!(loi.is_empty(), "{loi:#?}");
}
