//! XUAT-8.2 đối chiếu kho `quan_ao/_ket_qua.json` (CHỈ ĐỌC): số mảnh + tổng số tam giác của `doc_bo` phải khớp json.
//! `#[ignore]` vì đọc file thật. Bỏ bộ có tên thuộc danh sách loại / huyen / school / uniform. Không có kho → "chưa kiểm".
use std::path::Path;
use xuong_glb::kieu::doc_bo_tep;

const KHO: &str = "D:/single-person-v4/quan_ao";
/// Chuỗi con (chữ thường) của nguồn/tên file thuộc danh sách loại trong `nguoi3d/vi_du/_thong_ke_ds.py`.
const LOAI: &[&str] = &[
    "huyen", "school", "uniform", "sexy_girl", "dolia", "capheny", "sinestrea", "blackfang", "ancient_chinese_shoes", "anh2",
    "feel_female", "woman_seated", "crouching", "bikini_swimsuit_v7", "nv_tien_toc_xanh", "nv_xanh_tim", "nv_vay_xoe_xanh",
    "nv_suon_xam", "nv_vay_den_bot", "nv_toc_do_jean", "makima_than_tran", "mai_than_xanh", "hayley_dua", "diorama", "ada_wong_v2",
    "free_mmo", "evita_arena", "leona_crystalis", "makima_bathtub", "soft_glam_portrait_11101", "ponytail", "white_hair", "model_2",
];
const TRAN_MB: u64 = 40;

#[test]
#[ignore = "đọc file thật trong quan_ao/"]
fn so_bo_khop_ket_qua_json() {
    let duong = Path::new(KHO).join("_ket_qua.json");
    let Ok(s) = std::fs::read_to_string(&duong) else {
        println!("DO so_bo_khop=chua_kiem (không có {})", duong.display());
        return;
    };
    let j: serde_json::Value = serde_json::from_str(&s).expect("json hợp lệ");
    let (mut khop, mut tong, mut lech) = (0, 0, Vec::new());
    for b in j["bo"].as_array().expect("mảng bo") {
        let file = b["file"].as_str().unwrap_or("");
        let khoa = format!("{file} {} {}", b["nguon"].as_str().unwrap_or(""), b["bo"].as_str().unwrap_or("")).to_lowercase();
        if b["ok"].as_bool() == Some(false) || file.is_empty() || LOAI.iter().any(|k| khoa.contains(k)) {
            continue;
        }
        let tep = Path::new(KHO).join(file);
        let Ok(md) = std::fs::metadata(&tep) else { println!("bỏ qua {file}: không có trên đĩa"); continue };
        if md.len() > TRAN_MB << 20 {
            println!("bỏ qua {file}: {} MB > {TRAN_MB} MB", md.len() >> 20);
            continue;
        }
        tong += 1;
        let (so_manh, so_tam) = (b["manh"].as_array().map_or(0, Vec::len), b["tri"].as_u64().unwrap_or(0));
        match doc_bo_tep(&tep) {
            Ok(bo) => {
                let tam: u64 = bo.manh.iter().map(|m| m.tam.len() as u64).sum();
                let mut ten: Vec<&str> = bo.manh.iter().map(|m| m.ten.as_str()).collect();
                let mut mong: Vec<&str> = b["manh"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect();
                ten.sort_unstable();
                mong.sort_unstable();
                if ten != mong {
                    println!("  tên đọc: {:?}\n  tên json: {:?}", &ten[..ten.len().min(3)], &mong[..mong.len().min(3)]);
                    lech.push(format!("{file}: tên mảnh không khớp khoá json"));
                }
                println!("{file}: {} mảnh/{so_manh}, {tam} tam/{so_tam}, tên khớp={}", bo.manh.len(), ten == mong);
                if bo.manh.len() == so_manh && tam == so_tam { khop += 1 } else { lech.push(file.to_owned()) }
            }
            Err(e) => lech.push(format!("{file}: {e}")),
        }
    }
    println!("DO so_bo_khop={khop}/{tong}");
    assert!(lech.is_empty(), "lệch: {lech:?}");
}
