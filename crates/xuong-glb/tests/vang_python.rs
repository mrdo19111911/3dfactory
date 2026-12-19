//! Tách các GLB do Python ghi (`xuong/vang/xuat/*.glb`, golden KIEM-2.2). Thiếu thư mục/file → in "bỏ qua" và qua.
//! Gốc golden = `$XUONG_VANG` (thư mục `vang`), không thì đi lên từ CARGO_MANIFEST_DIR tìm `vang/xuat`.
use std::path::PathBuf;
use xuong_glb::kieu::{dong_goi_byte, tach};

fn thu_muc_xuat() -> Option<PathBuf> {
    if let Some(g) = std::env::var_os("XUONG_VANG") {
        return Some(PathBuf::from(g).join("xuat"));
    }
    let goc = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    goc.ancestors().map(|a| a.join("vang").join("xuat")).find(|p| p.is_dir())
}

fn ds_glb() -> Vec<PathBuf> {
    let Some(tm) = thu_muc_xuat() else { return Vec::new() };
    let Ok(rd) = std::fs::read_dir(&tm) else { return Vec::new() };
    let mut v: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("glb")))
        .collect();
    v.sort();
    v
}

/// Byte JSON thô trong chunk 0 (bỏ dấu cách đệm cuối).
fn json_tho(g: &[u8]) -> &[u8] {
    let dai = u32::from_le_bytes(g[12..16].try_into().unwrap()) as usize;
    let js = &g[20..20 + dai];
    let cuoi = js.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
    &js[..cuoi]
}

#[test]
fn tach_glb_python() {
    if thu_muc_xuat().is_none() {
        println!("bỏ qua: không có thư mục golden vang/xuat");
        return;
    }
    let ds = ds_glb();
    // Thư mục golden có mặt thì phải đủ 11 ca (KHOA.md).
    assert_eq!(ds.len(), 11, "thiếu GLB Python trong {:?}: chỉ có {} file", thu_muc_xuat(), ds.len());
    for p in &ds {
        let ten = p.file_name().unwrap().to_string_lossy();
        let g = std::fs::read(p).unwrap();
        let t = tach(&g).unwrap_or_else(|e| panic!("{ten}: {e}"));
        assert!(t.json.is_object(), "{ten}: JSON không phải object");
        if let Some(bl) = t.json["buffers"][0]["byteLength"].as_u64() {
            let bl = bl as usize;
            assert!(bl <= t.bin.len() && t.bin.len() - bl < 4, "{ten}: byteLength {bl} ≠ BIN {}", t.bin.len());
        } else {
            assert!(t.bin.is_empty(), "{ten}: có BIN mà không có buffers[0].byteLength");
        }
        // Khung GLB: ghép lại từ JSON thô + BIN phải trùng byte (kiểm cách đệm/căn/header giống Python).
        assert_eq!(dong_goi_byte(json_tho(&g), &t.bin).unwrap(), g, "{ten}: đóng gói lại từ JSON thô khác byte");
        // Ghép lại từ JSON đã parse: chỉ báo, vì serde_json xếp khoá theo ABC và in số khác `json.dumps` của Python.
        let lai = t.dong_goi().unwrap();
        if lai == g {
            println!("{ten}: đóng gói lại từ JSON đã parse TRÙNG byte");
        } else {
            let cung_gia_tri = serde_json::from_slice::<serde_json::Value>(json_tho(&g)).unwrap() == t.json;
            assert!(cung_gia_tri, "{ten}: JSON đã parse khác giá trị JSON thô của file");
            let ly_do = "JSON cùng giá trị nhưng khác chữ (thứ tự khoá BTreeMap / cách in số của serde_json)";
            println!("{ten}: đóng gói lại từ JSON đã parse KHÁC byte ({} vs {} byte): {ly_do}", lai.len(), g.len());
        }
        match gltf::Gltf::from_slice(&g) {
            Ok(_) => println!("{ten}: crate gltf đọc Ok"),
            Err(e) => println!("{ten}: crate gltf báo lỗi: {e}"),
        }
    }
    println!("đã tách {} GLB Python", ds.len());
}
