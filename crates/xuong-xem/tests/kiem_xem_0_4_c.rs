//! Kiểm độc lập XEM-0.4 vòng 2 (người kiểm, không phải tác giả): mốc thưa / lạ, bước ≤ 1 µs, trần tổng khung × kênh,
//! tên mặc định nút gạt qua mọi tổ hợp tên mesh, hoạt ảnh `di_bo` của file thật. Bộ dựng GLB RIÊNG (chép gọn từ phần B).
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::{Duration, Instant};
use xuong_xem::doc::doc_glb;
use xuong_xem::hoat::lay_mau;
use xuong_xem::kieu::{NhanVat, TuThe};

const MM: &str = r#","min":[-100,-100,-100],"max":[100,100,100]"#;
const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";

#[derive(Default)]
struct G {
    bin: Vec<u8>,
    views: Vec<String>,
    accs: Vec<String>,
}

impl G {
    fn f(&mut self, v: &[f32], kieu: &str, n: usize, them: &str) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.views.push(format!(r#"{{"buffer":0,"byteOffset":{},"byteLength":{}}}"#, self.bin.len(), b.len()));
        self.bin.extend_from_slice(&b);
        let vi = self.views.len() - 1;
        self.accs.push(format!(r#"{{"bufferView":{vi},"componentType":5126,"count":{n},"type":"{kieu}"{them}}}"#));
        self.accs.len() - 1
    }
    fn glb(&self, than: &str) -> Vec<u8> {
        let mut bin = self.bin.clone();
        bin.resize(bin.len().div_ceil(4).max(1) * 4, 0);
        let (v, a) = (self.views.join(","), self.accs.join(","));
        let mut j = format!(r#"{{"asset":{{"version":"2.0"}},{than},"buffers":[{{"byteLength":{}}}],"bufferViews":[{v}],"accessors":[{a}]}}"#, bin.len()).into_bytes();
        j.resize(j.len().div_ceil(4) * 4, b' ');
        let mut r = b"glTF".to_vec();
        for x in [2u32, (28 + j.len() + bin.len()) as u32, j.len() as u32] {
            r.extend_from_slice(&x.to_le_bytes());
        }
        let dai = (bin.len() as u32).to_le_bytes();
        r.extend([&b"JSON"[..], &j[..], &dai[..], &b"BIN\0"[..], &bin[..]].concat());
        r
    }
}

fn doc(ten: &str, b: &[u8]) -> Result<Result<NhanVat, String>, ()> {
    let p = std::env::temp_dir().join(format!("kx04c_{ten}_{}.glb", std::process::id()));
    std::fs::write(&p, b).unwrap();
    let kq = catch_unwind(AssertUnwindSafe(|| doc_glb(&p))).map_err(|_| ());
    let _ = std::fs::remove_file(&p);
    kq
}

/// Một joint "x" + tam giác có skin. `hoat[a][c]` = mốc của kênh c trong hoạt ảnh a; mọi kênh dời nút 0,
/// giá trị ở mốc thứ i là (i, 0, 0). min/max chỉ tính trên mốc hữu hạn (NaN vẫn nằm trong bộ đệm).
fn glb_hoat(hoat: &[Vec<Vec<f32>>]) -> Vec<u8> {
    let mut g = G::default();
    let p = g.f(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], "VEC3", 3, MM);
    let w = g.f(&[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.], "VEC4", 3, "");
    let mut ds = vec![];
    for (ai, kenh) in hoat.iter().enumerate() {
        let (mut sm, mut kn) = (vec![], vec![]);
        for (c, m) in kenh.iter().enumerate() {
            let huu = m.iter().copied().filter(|x| x.is_finite());
            let (lo, hi) = (huu.clone().fold(f32::MAX, f32::min), huu.fold(f32::MIN, f32::max));
            let vao = g.f(m, "SCALAR", m.len(), &format!(r#","min":[{lo}],"max":[{hi}]"#));
            let gt: Vec<f32> = (0..m.len()).flat_map(|i| [i as f32, 0., 0.]).collect();
            let ra = g.f(&gt, "VEC3", m.len(), "");
            sm.push(format!(r#"{{"input":{vao},"output":{ra}}}"#));
            kn.push(format!(r#"{{"sampler":{c},"target":{{"node":0,"path":"translation"}}}}"#));
        }
        ds.push(format!(r#"{{"name":"h{ai}","samplers":[{}],"channels":[{}]}}"#, sm.join(","), kn.join(",")));
    }
    // JOINTS_0 dạng float không hợp lệ → dùng u8 VEC4 qua một view riêng.
    let jv = { g.f(&[0.0; 3], "SCALAR", 3, "") };
    g.accs[jv] = g.accs[jv].replace(r#""componentType":5126,"count":3,"type":"SCALAR""#, r#""componentType":5121,"count":3,"type":"VEC4""#);
    g.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"name":"x"}},{{"mesh":0,"skin":0}}],"skins":[{{"joints":[0]}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{p},"JOINTS_0":{jv},"WEIGHTS_0":{w}}}}}]}}],"animations":[{}]"#,
        ds.join(",")
    ))
}

/// Đọc, đo thời gian; panic → lỗi test.
fn chay(ten: &str, hoat: &[Vec<Vec<f32>>]) -> (Result<NhanVat, String>, Duration) {
    let b = glb_hoat(hoat);
    let t0 = Instant::now();
    let kq = doc(ten, &b).unwrap_or_else(|_| panic!("{ten}: PANIC khi đọc"));
    (kq, t0.elapsed())
}

#[test]
fn v2_moc_la_khong_panic_va_dung_tai_moc() {
    let nan = f32::NAN;
    let ca: Vec<(&str, Vec<f32>)> = vec![
        ("thua_60", vec![0., 60., 120.]),
        ("thua_100", vec![0., 100.]),
        ("thua_1e5", vec![0., 1e5]),
        ("khong_deu_thua", vec![0., 0.1, 500., 1000.]),
        ("khong_deu_rat_thua", vec![0., 1., 5000.]),
        ("mot_moc", vec![5.]),
        ("trung_nhau_het", vec![2., 2., 2.]),
        ("trung_o_giua", vec![0., 1., 1., 2.]),
        ("giam_dan", vec![2., 1., 0.]),
        ("lon_xon", vec![1., 0., 2.]),
        ("co_nan", vec![nan, 1., 2.]),
        ("am", vec![-5., 0., 5.]),
        ("am_rat_xa", vec![-1e6, 0.]),
    ];
    for (ten, m) in ca {
        let (kq, tg) = chay(ten, &[vec![m.clone()]]);
        let nv = match kq {
            Err(e) => {
                println!("[V2-moc] {ten}: Err sau {tg:?}: {}", e.rsplit(": ").next().unwrap_or(""));
                assert!(tg < Duration::from_secs(1));
                continue;
            }
            Ok(nv) => nv,
        };
        let a = &nv.hoat_anh[0];
        println!("[V2-moc] {ten}: Ok sau {tg:?}, fps {} khung {}", a.fps, a.so_khung);
        assert!(a.so_khung == 0 || (a.fps.is_finite() && a.fps > 0.0), "{ten}: fps {}", a.fps);
        // Giá trị tại mốc gốc (chỉ xét dãy tăng ngặt, hữu hạn): lấy mẫu lúc chạy tại t = mốc − mốc đầu.
        let tang = m.iter().all(|x| x.is_finite()) && m.windows(2).all(|c| c[1] > c[0]);
        if tang && a.so_khung > 0 {
            let mut tt = TuThe::default();
            for (i, &moc) in m.iter().enumerate() {
                lay_mau(&nv, a, (moc - m[0]).min(a.dai_giay() - 1e-3).max(0.0), &mut tt);
                let x = tt.cuc_bo[0].t.x;
                let mong = if moc - m[0] >= a.dai_giay() { 0.0 } else { i as f32 };
                assert!((x - mong).abs() < 1e-3, "{ten}: mốc {moc} → x = {x}, mong {mong}");
            }
        }
        let mut tt = TuThe::default();
        for g in [f32::NAN, -1.0, 0.0, 1e9, f32::INFINITY] {
            lay_mau(&nv, a, g, &mut tt); // không panic với thời điểm lạ
        }
    }
}

#[test]
fn v2_buoc_nho_luon_err() {
    let ca: Vec<(&str, Vec<Vec<f32>>)> = vec![
        ("1us_mot_kenh", vec![(0..1001).map(|k| k as f32 * 1e-6).collect()]),
        ("1us_hai_kenh", vec![vec![0., 1e-6], vec![1., 1. + 1e-6]]),
        ("0.5us_hai_kenh", vec![vec![0., 5e-7], vec![3., 3. + 5e-7]]),
        ("0.1us_khong_deu", vec![vec![0., 1e-7, 3e-7], vec![1., 1. + 2e-7]]),
        ("2us_mot_kenh", vec![vec![0., 2e-6, 4e-6]]),
        ("0.5ms", vec![vec![0., 5e-4, 1e-3]]),
    ];
    let mut ok = vec![];
    for (ten, k) in ca {
        let (kq, tg) = chay(ten, &[k]);
        println!("[V2-buoc] {ten}: {tg:?} → {:?}", kq.as_ref().map(|n| n.hoat_anh[0].so_khung).map_err(|e| e.rsplit(": ").next().unwrap_or("").to_owned()));
        assert!(tg < Duration::from_secs(1));
        if kq.is_ok() {
            ok.push(ten);
        }
    }
    assert!(ok.is_empty(), "bước nhỏ mà vẫn Ok: {ok:?}");
}

#[test]
fn v2_tran_tong_khung_nhan_kenh() {
    // Kênh [0, 1, 3333.3]: không đều → 30 fps → 100 000 khung. 2·10^7 / 10^5 = 200 kênh là đúng trần.
    let k = vec![0f32, 1., 3333.3];
    for (ten, hoat, mong_err) in [
        ("201_kenh_1_hoat", vec![vec![k.clone(); 201]], true),
        ("67_kenh_x_3_hoat", vec![vec![k.clone(); 67]; 3], true),
        ("200_kenh_dung_tran", vec![vec![k.clone(); 200]], false),
        ("100_kenh_x_2_hoat_dung_tran", vec![vec![k.clone(); 100]; 2], false),
    ] {
        let (kq, tg) = chay(ten, &hoat);
        println!("[V2-tran] {ten}: {tg:?} → {:?}", kq.as_ref().map(|n| n.hoat_anh[0].so_khung).map_err(|e| e.rsplit(": ").next().unwrap_or("").to_owned()));
        assert_eq!(kq.is_err(), mong_err, "{ten}");
        if mong_err {
            assert!(tg < Duration::from_secs(1), "{ten}: Err phải nhanh");
        }
    }
}

/// Ba mesh, mỗi mesh một nút gạt KHÔNG tên; trả danh sách tên nút gạt đọc ra.
fn ten_gat(ten_mesh: [Option<&str>; 3], ten_dat: Option<(usize, &str)>) -> Vec<String> {
    let mut g = G::default();
    let p = g.f(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], "VEC3", 3, MM);
    let d = g.f(&[0., 0., 0., 0., 0., 0., 0., 0., 0.3], "VEC3", 3, MM);
    let m: Vec<String> = (0..3)
        .map(|k| {
            let ten = ten_mesh[k].map_or(String::new(), |t| format!(r#""name":"{t}","#));
            let ex = match ten_dat {
                Some((i, t)) if i == k => format!(r#""extras":{{"targetNames":["{t}"]}},"#),
                _ => String::new(),
            };
            format!(r#"{{{ten}{ex}"primitives":[{{"attributes":{{"POSITION":{p}}},"targets":[{{"POSITION":{d}}}]}}]}}"#)
        })
        .collect();
    let b = g.glb(&format!(r#""scene":0,"scenes":[{{"nodes":[0,1,2]}}],"nodes":[{{"mesh":0}},{{"mesh":1}},{{"mesh":2}}],"meshes":[{}]"#, m.join(",")));
    let nv = doc("ten", &b).unwrap().expect("đọc được");
    nv.hinh.iter().map(|h| h.ten.clone()).collect()
}

#[test]
fn v2_ten_mac_dinh_khong_trung() {
    let bo: [Option<&str>; 8] = [None, Some("a"), Some("luoi_0"), Some("luoi_1"), Some("luoi_2"), Some("luoi_1~"), Some("luoi_0~"), Some("a_hinh_0")];
    let (mut so_ca, mut sai) = (0, vec![]);
    for x in bo {
        for y in bo {
            for z in bo {
                so_ca += 1;
                let ten = ten_gat([x, y, z], None);
                if ten.len() != 3 {
                    sai.push(format!("{:?} → {ten:?}", [x, y, z]));
                }
            }
        }
    }
    println!("[V2-ten] {so_ca} tổ hợp tên mesh, {} tổ hợp bị gộp", sai.len());
    // Ghi nhận (không chặn): nút gạt CÓ tên thật trùng tên mặc định của mesh khác.
    let gop = ten_gat([Some("a"), Some("b"), None], Some((1, "a_hinh_0")));
    println!("[V2-ten] mesh 'a' (không tên) + mesh 'b' có nút gạt tên 'a_hinh_0' → {gop:?}");
    assert!(sai.is_empty(), "{sai:#?}");
}

#[test]
fn v2_file_that_di_bo_giu_nguyen() {
    if !Path::new(NGUOI).exists() {
        return;
    }
    let nv = doc_glb(Path::new(NGUOI)).expect("đọc được");
    let a = &nv.hoat_anh[0];
    println!("[V2-that] đỉnh {} xương {} nút gạt {} | '{}' {} khung @ {} fps, dài {} s", nv.dinh.len(), nv.xuong.len(), nv.hinh.len(), a.ten, a.so_khung, a.fps, a.dai_giay());
    // Vòng 1 (và nguoi_khung.json): di_bo 32 khung @ 30 fps.
    assert_eq!((nv.dinh.len(), a.ten.as_str(), a.so_khung, a.fps), (36_030, "di_bo", 32, 30.0));
}
