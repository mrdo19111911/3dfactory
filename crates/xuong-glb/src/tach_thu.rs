//! Test đơn vị tách GLB (XUAT-1.4): GLB hỏng → lỗi rõ từng loại; tach(dong_goi(x)) = x.
use super::tach;
use crate::dong_goi::dong_goi_byte;
use crate::kieu::{BoDem, GlbTho, KieuPhan, LoiGlb};
use serde_json::json;

/// GLB hợp lệ nhỏ: JSON 25 byte (đệm lên 28) + BIN 5 byte (đệm lên 8).
fn mau() -> Vec<u8> {
    dong_goi_byte(br#"{"asset":{"version":"2.0"}}"#, &[1, 2, 3, 4, 5]).unwrap()
}

fn dat_u32(b: &mut [u8], i: usize, v: u32) {
    b[i..i + 4].copy_from_slice(&v.to_le_bytes());
}

#[test]
fn mau_tach_duoc() {
    let t = tach(&mau()).unwrap();
    assert_eq!(t.json, json!({ "asset": { "version": "2.0" } }));
    assert_eq!(t.bin, vec![1, 2, 3, 4, 5, 0, 0, 0]);
}

#[test]
fn glb_hong_bao_dung_loai() {
    let g = mau();
    let l0 = 28usize; // độ dài chunk JSON đã đệm
    let mut ca: Vec<(&str, Vec<u8>, LoiGlb)> = Vec::new();
    ca.push(("quá ngắn", g[..8].to_vec(), LoiGlb::QuaNgan { can: 12, co: 8 }));
    let mut b = g.clone();
    b[0] = b'x';
    ca.push(("sai magic", b, LoiGlb::SaiMagic(0x4654_6C78)));
    let mut b = g.clone();
    dat_u32(&mut b, 4, 1);
    ca.push(("sai phiên bản", b, LoiGlb::SaiPhienBan(1)));
    let mut b = g.clone();
    b.extend_from_slice(&[0; 4]);
    ca.push(("thừa byte", b, LoiGlb::SaiDoDai { header: g.len() as u32, thuc: g.len() + 4 }));
    let b = g[..g.len() - 4].to_vec();
    ca.push(("cụt", b, LoiGlb::SaiDoDai { header: g.len() as u32, thuc: g.len() - 4 }));
    let mut b = g.clone();
    dat_u32(&mut b, 12, 27);
    ca.push(("JSON không căn 4", b, LoiGlb::KhongCan4 { chunk: 0, dai: 27 }));
    let mut b = g.clone();
    dat_u32(&mut b, 20 + l0, 6);
    ca.push(("BIN không căn 4", b, LoiGlb::KhongCan4 { chunk: 1, dai: 6 }));
    let mut b = g.clone();
    dat_u32(&mut b, 20 + l0, 64);
    ca.push(("BIN tràn", b, LoiGlb::ChunkTran { chunk: 1 }));
    let mut b = g.clone();
    dat_u32(&mut b, 12, 400);
    ca.push(("JSON tràn", b, LoiGlb::ChunkTran { chunk: 0 }));
    let mut b = g.clone();
    dat_u32(&mut b, 16, 0x004E_4942);
    ca.push(("chunk 0 không phải JSON", b, LoiGlb::SaiKieuChunk { chunk: 0, kieu: 0x004E_4942 }));
    let mut b = g.clone();
    dat_u32(&mut b, 24 + l0, 0x1234_5678);
    ca.push(("chunk 1 không phải BIN", b, LoiGlb::SaiKieuChunk { chunk: 1, kieu: 0x1234_5678 }));
    for (ten, b, mong) in ca {
        assert_eq!(tach(&b), Err(mong.clone()), "ca '{ten}'");
        assert!(!mong.to_string().is_empty());
    }
}

#[test]
fn json_hong() {
    let b = dong_goi_byte(br#"{"asset":"#, &[]).unwrap();
    assert!(matches!(tach(&b), Err(LoiGlb::JsonHong(_))));
    let b = dong_goi_byte(&[0xFF, 0xFE, b'{', b'}'], &[]).unwrap();
    assert!(matches!(tach(&b), Err(LoiGlb::JsonHong(m)) if m.contains("UTF-8")));
}

#[test]
fn chi_header_dung_nhung_khong_chunk() {
    let mut b = vec![0u8; 12];
    dat_u32(&mut b, 0, 0x4654_6C67);
    dat_u32(&mut b, 4, 2);
    dat_u32(&mut b, 8, 12);
    assert_eq!(tach(&b), Err(LoiGlb::QuaNgan { can: 20, co: 12 }));
}

#[test]
fn khu_hoi_dong_goi_tach() {
    for (_, g) in crate::gia::ba_glb_gia() {
        let t = tach(&g).unwrap();
        assert_eq!(t.dong_goi().unwrap(), g, "đóng gói lại GLB giả phải trùng byte");
    }
    // Nhiều cỡ BIN, JSON có ký tự Unicode.
    for n in 1..=13usize {
        let mut bo = BoDem::moi();
        let du: Vec<u8> = (0..n as u8).collect();
        bo.them_u8(&du, KieuPhan::Scalar, None, true).unwrap();
        let bin = bo.bin.clone();
        let js = json!({ "asset": { "version": "2.0" }, "ten": "nút gạt ✓", "n": n });
        let g = bo.dong_goi(js.clone()).unwrap();
        let GlbTho { json, bin: bin_ra } = tach(&g).unwrap();
        assert_eq!(bin_ra, bin);
        assert_eq!(json["ten"], js["ten"]);
        assert_eq!(json["buffers"][0]["byteLength"], json!(bin.len()));
    }
}
