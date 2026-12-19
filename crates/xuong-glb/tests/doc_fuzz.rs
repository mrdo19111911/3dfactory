//! Fuzz tất định cho `doc` và `doc_bo`: cắt cụt, lật byte (cả tệp / riêng vùng JSON), đổi số/chuỗi JSON sang giá
//! trị cực đoan. Hạt GỒM hoạt ảnh (GLB tự dựng + các ca vàng nhỏ trong `vang/xuat`). Mọi biến thể: Ok hoặc Err,
//! 0 panic. Chạy song song vài luồng để giữ dưới ~30 s ở bản debug.
mod chung_doc;
use chung_doc::Dung;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use xuong_glb::kieu::{doc, doc_bo, tach, GlbTho};

const SO_BIEN_THE: usize = 20_000;
const SO_LUONG: usize = 4;

struct Rng(u64);
impl Rng {
    fn tiep(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize
    }
}

/// Hạt tự dựng có skin + hoạt ảnh translation/rotation + nút gạt (nên luôn có, không phụ thuộc đĩa).
fn hat_tu_dung() -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let gat = d.f32(&[0., 0., 0., 0., 0.5, 0., 0., 0., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[0,0.5,0]"#);
    let moc = d.f32(&[0.0, 0.5, 1.0], 1, "SCALAR", "");
    let tr = d.f32(&[0., 1., 0., 0., 2., 0., 0., 3., 0.], 3, "VEC3", "");
    let xoay = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0., 1.], 4, "VEC4", "");
    let tg = d.f32(&[0., 0.5, 1.0], 1, "SCALAR", "");
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0]}}],
"nodes":[{{"mesh":0,"skin":0}},{{"name":"a","children":[2]}},{{"name":"b","translation":[0,1,0]}}],
"skins":[{{"joints":[1,2]}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{gat}}}]}}]}}],
"animations":[{{"samplers":[{{"input":{moc},"output":{tr}}},{{"input":{tg},"output":{xoay}}}],
"channels":[{{"sampler":0,"target":{{"node":2,"path":"translation"}}}},{{"sampler":1,"target":{{"node":1,"path":"rotation"}}}}]}}]"#
    ))
}

fn cac_hat() -> Vec<(String, Vec<u8>)> {
    let mut v = vec![("tu_dung".to_string(), hat_tu_dung())];
    for ca in ["gia", "ng_g1_k4_s4", "ng_g3_k4_s8_lat", "ng_g3_k8_s4"] {
        let p = xuong_vang::nap::thu_muc_goc().join("xuat").join(format!("{ca}.glb"));
        if let Ok(g) = std::fs::read(&p) {
            v.push((ca.to_string(), g));
        }
    }
    v.push(("panic_path".into(), include_bytes!("du_lieu_hong/panic_target_path.glb").to_vec()));
    v.push(("panic_node".into(), include_bytes!("du_lieu_hong/panic_target_node.glb").to_vec()));
    v
}

/// Duyệt các lá (số/chuỗi) của `v`; gọi `f` ở lá thứ `*k` (đếm lùi), trả true khi đã gọi.
fn lat_la(v: &mut Value, k: &mut usize, f: &mut dyn FnMut(&mut Value)) -> bool {
    match v {
        Value::Array(a) => a.iter_mut().any(|x| lat_la(x, k, f)),
        Value::Object(o) => o.values_mut().any(|x| lat_la(x, k, f)),
        Value::Number(_) | Value::String(_) => {
            if *k == 0 {
                f(v);
                return true;
            }
            *k -= 1;
            false
        }
        _ => false,
    }
}

fn dem_la(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.iter().map(dem_la).sum(),
        Value::Object(o) => o.values().map(dem_la).sum(),
        Value::Number(_) | Value::String(_) => 1,
        _ => 0,
    }
}

/// Biến thể thứ `i` của `hat` (cùng `i` → cùng kết quả).
fn bien_the(hat: &[u8], goc: &GlbTho, r: &mut Rng) -> Vec<u8> {
    let cuc_doan = [json!(0), json!(1), json!(2), json!(255), json!(256), json!(65535), json!(65536), json!(4294967295u64), json!(4294967296u64), json!(u64::MAX), json!(-1), json!(1e30), json!(0.5), json!("x")];
    match r.tiep() % 5 {
        0 => hat[..r.tiep() % hat.len()].to_vec(),
        1 => {
            let mut h = hat.to_vec();
            (0..1 + r.tiep() % 6).for_each(|_| { let i = r.tiep() % h.len(); h[i] ^= 1 << (r.tiep() % 8); });
            h
        }
        2 => {
            // Riêng vùng JSON (sau 20 byte header): bắt các chữ khoá như 'translation'.
            let mut h = hat.to_vec();
            let json_dai = u32::from_le_bytes([h[12], h[13], h[14], h[15]]) as usize;
            let i = 20 + r.tiep() % json_dai.min(h.len() - 20).max(1);
            h[i] = (r.tiep() & 0xFF) as u8;
            h
        }
        _ => {
            let mut t = GlbTho { json: goc.json.clone(), bin: goc.bin.clone() };
            let mut k = r.tiep() % dem_la(&t.json).max(1);
            let gt = cuc_doan[r.tiep() % cuc_doan.len()].clone();
            let chuoi = r.tiep() % 2 == 0;
            lat_la(&mut t.json, &mut k, &mut |v| match (&v, chuoi) {
                (Value::String(s), true) => *v = Value::String(s.chars().rev().chain("Z".chars()).collect()),
                _ => *v = gt.clone(),
            });
            t.dong_goi().unwrap_or_else(|_| hat.to_vec())
        }
    }
}

#[test]
fn fuzz_doc_va_doc_bo_khong_panic() {
    let hat: Vec<(String, Vec<u8>)> = cac_hat();
    assert!(hat.len() >= 3, "phải có hạt có hoạt ảnh");
    let goc: Vec<GlbTho> = hat.iter().map(|(_, g)| tach(g).expect("hạt hợp lệ")).collect();
    let (panic_, ok, loi) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for luong in 0..SO_LUONG {
            let (hat, goc, panic_, ok, loi) = (&hat, &goc, &panic_, &ok, &loi);
            s.spawn(move || {
                let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ (luong as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03));
                for n in 0..SO_BIEN_THE / SO_LUONG {
                    let h = n % hat.len();
                    let b = bien_the(&hat[h].1, &goc[h], &mut r);
                    let kq = std::panic::catch_unwind(|| (doc(&b).is_ok(), doc_bo(&b).is_ok()));
                    match kq {
                        Err(_) => {
                            eprintln!("PANIC hạt {} luồng {luong} biến thể {n}", hat[h].0);
                            panic_.fetch_add(1, Ordering::Relaxed);
                        }
                        Ok((a, c)) => {
                            let (o, l) = if a { (1, 0) } else { (0, 1) };
                            ok.fetch_add(o + usize::from(c), Ordering::Relaxed);
                            loi.fetch_add(l + usize::from(!c), Ordering::Relaxed);
                        }
                    }
                }
            });
        }
    });
    println!("DO fuzz bien_the={SO_BIEN_THE} luot={} ok={} err={} panic={}", SO_BIEN_THE * 2, ok.load(Ordering::Relaxed), loi.load(Ordering::Relaxed), panic_.load(Ordering::Relaxed));
    assert_eq!(panic_.load(Ordering::Relaxed), 0, "có biến thể làm panic");
}
