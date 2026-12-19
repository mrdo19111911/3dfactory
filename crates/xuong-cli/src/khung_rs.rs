//! GD-9.2 — Plugin Rust NỘI BỘ `khung_rs` (cài trait `Plugin` của `xuong-loi`), thay dần plugin Python `khung`.
//! Lệnh `khung_rs.nguoi`: người từ nguồn (`xuong-nguon` qua đường ghép của `xuong-app`) + thanh trượt + động tác →
//! GLB (hoặc bản web) + VRM + báo cáo JSON, bằng bộ xuất thật của `xuong-xuat`/`xuong-vrm`/`xuong-xuat-web`.
//! Cổng ra: `mesh` (glb), `vrm` (vrm), `bao_cao` (json). Tham số như `khung.nguoi` (trừ `mat`: nút gạt ARKit đến từ nguồn)
//! + `dang_mesh` (glb | web). `du_lieu` "-": biến `XUONG_NGUON_MAC_DINH` nếu có, không thì NGƯỜI GIẢ (tầng giả, có cảnh báo
//! trong `bao_cao`). Plugin Python `khung` vẫn chạy song song, là đáp án đối chiếu (VAI_TRO_CLI_CU.md).
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use serde_json::json;
use xuong_app::kieu::DuAn;
use xuong_app::xuat_cli::{self, DangCli, NguonCli, NguoiDung};
use xuong_kieu::kieu::TuyChonDung;
use xuong_loi::{Cong, KetQua, Loi, MoTaLenh, Plugin, YeuCau};

use crate::lenh_xuat::loi_tu;

pub struct KhungRs;

fn cong(ten: &str, loai: &str) -> Cong {
    Cong { ten: ten.into(), loai: loai.into(), tuy_chon: false }
}

fn sai(t: impl Into<String>) -> Loi {
    Loi::YeuCauSai(format!("khung_rs.nguoi: {}", t.into()))
}

/// "ten=gia_tri;ten2=gia_tri2" → bảng; "-" hoặc rỗng = không chỉnh. Tách ở dấu `=` cuối (tên được có dấu cách).
fn doc_thanh(chuoi: &str) -> Result<BTreeMap<String, f32>, Loi> {
    let mut ra = BTreeMap::new();
    if matches!(chuoi.trim(), "" | "-") {
        return Ok(ra);
    }
    for muc in chuoi.split(';').filter(|m| !m.trim().is_empty()) {
        let (ten, gia_tri) = muc.rsplit_once('=').filter(|(t, _)| !t.trim().is_empty()).ok_or_else(|| sai(format!("mục thanh trượt sai cú pháp: {muc:?} (cần ten=gia_tri)")))?;
        let v: f32 = gia_tri.trim().parse().map_err(|_| sai(format!("thanh `{}`: `{gia_tri}` không phải số", ten.trim())))?;
        if !v.is_finite() {
            return Err(sai(format!("thanh `{}`: số không hữu hạn", ten.trim())));
        }
        ra.insert(ten.trim().to_string(), v);
    }
    Ok(ra)
}

fn co_bat(ts: &BTreeMap<String, String>, ten: &str) -> Result<bool, Loi> {
    match ts[ten].trim() {
        "1" => Ok(true),
        "0" => Ok(false),
        v => Err(sai(format!("`{ten}` = `{v}`, cần 1 hoặc 0"))),
    }
}

/// Nguồn từ `du_lieu`; kèm cảnh báo khi phải dùng người giả.
fn chon_nguon(du_lieu: &str) -> (NguonCli, Option<String>) {
    let mac_dinh = std::env::var_os("XUONG_NGUON_MAC_DINH").filter(|s| !s.is_empty()).map(PathBuf::from);
    match (du_lieu.trim(), mac_dinh) {
        ("-" | "", Some(p)) => (NguonCli::Tep(p), None),
        ("-" | "", None) => (
            NguonCli::Gia,
            Some("du_lieu = `-` mà không có XUONG_NGUON_MAC_DINH: dùng NGƯỜI GIẢ (tầng giả), không phải nhân vật thật".into()),
        ),
        (p, _) => (NguonCli::Tep(p.into()), None),
    }
}

impl KhungRs {
    fn mo_ta_nguoi() -> MoTaLenh {
        let ts = |cap: &[(&str, &str)]| cap.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        MoTaLenh {
            ten: "nguoi".into(),
            mo_ta: "dựng người bằng Rust (nguồn + thanh trượt + động tác), ghi GLB/web, VRM và báo cáo JSON".into(),
            vao: vec![],
            ra: vec![cong("mesh", "glb"), cong("vrm", "vrm"), cong("bao_cao", "json")],
            tham_so: ts(&[
                ("thanh", "-"),
                ("du_lieu", "-"),
                ("dong_tac", "di_bo"),
                ("ha_tay", "50"),
                ("phu", "1"),
                ("k", "4"),
                ("dang_mesh", "glb"),
            ]),
        }
    }

    /// Thêm xương phụ (nếu `phu`) rồi ghi 3 tệp. Trả (mô tả ngắn, báo cáo).
    fn xuat_ba(nguoi: &mut NguoiDung, phu: bool, clip: Option<&str>, dang_mesh: DangCli, k: u8, yc: &YeuCau) -> Result<serde_json::Value, Loi> {
        if phu && !nguoi.nhan_vat.ghi_chu.contains_key("xuong_phu") {
            nguoi.nhan_vat = xuong_phu::cau_hinh::them_mac_dinh(&nguoi.nhan_vat).map_err(|e| Loi::ChayLoi(format!("khung_rs.nguoi: thêm xương phụ: {e}")))?;
            // thêm xương phụ đổi số xương → sinh lại chuyển động trên khung mới
            if let (Some(clip), true) = (clip, nguoi.chuyen_dong.is_some()) {
                nguoi.chuyen_dong = Some(xuat_cli::sinh_chuyen_dong(&nguoi.nhan_vat, clip).map_err(loi_tu)?);
            }
        }
        let mesh = xuat_cli::xuat_byte(dang_mesh, nguoi, k, None).map_err(loi_tu)?;
        let vrm = xuat_cli::xuat_byte(DangCli::Vrm, nguoi, 0, None).map_err(loi_tu)?;
        for (cong, byte) in [("mesh", &mesh.byte), ("vrm", &vrm.byte)] {
            xuong_app::ghep::xuat::ghi_tep(&yc.ra[cong], byte, true).map_err(Loi::Dia)?;
        }
        let nv = &nguoi.nhan_vat;
        Ok(json!({
            "nguon": nguoi.nguon, "so_xuong": nv.khung.so_xuong(), "so_dinh": nv.dinh.len(), "so_tam": nv.tam.len(),
            "so_hinh": nv.hinh.len(), "co_chuyen_dong": nguoi.chuyen_dong.is_some(), "phu": phu,
            "byte_mesh": mesh.byte.len(), "byte_vrm": vrm.byte.len(), "dang_mesh": dang_mesh.ten(),
            "canh_bao_mesh": mesh.canh_bao, "canh_bao_vrm": vrm.canh_bao,
        }))
    }

    fn chay_nguoi(&self, yc: &YeuCau) -> Result<KetQua, Loi> {
        let t0 = Instant::now();
        let ts = Self::mo_ta_nguoi().kiem("khung_rs", yc)?;
        let k: u8 = ts["k"].trim().parse().ok().filter(|k| matches!(k, 4 | 8)).ok_or_else(|| sai(format!("k = `{}`, cần 4 hoặc 8", ts["k"])))?;
        let ha_tay: f32 = ts["ha_tay"].trim().parse().ok().filter(|h: &f32| h.is_finite()).ok_or_else(|| sai(format!("ha_tay = `{}` không phải số", ts["ha_tay"])))?;
        let phu = co_bat(&ts, "phu")?;
        let dang_mesh = DangCli::tu_chu(&ts["dang_mesh"]).filter(|d| *d != DangCli::Vrm).ok_or_else(|| sai(format!("dang_mesh = `{}`, cần glb hoặc web", ts["dang_mesh"])))?;
        let thanh = doc_thanh(&ts["thanh"])?;
        let (nguon, canh_bao_nguon) = chon_nguon(&ts["du_lieu"]);
        let n = xuat_cli::nguon_ghep(&nguon, Some(TuyChonDung { ha_tay_do: ha_tay, so_xuong_moi_dinh: 0 })).map_err(loi_tu)?;
        if let Some(t) = thanh.keys().find(|t| !n.may_nguoi.thanh().iter().any(|x| &x.ten == *t)) {
            let co: Vec<&str> = n.may_nguoi.thanh().iter().map(|x| x.ten.as_str()).take(12).collect();
            return Err(sai(format!("không có thanh trượt `{t}` (một số thanh có: {co:?})")));
        }
        let dong_tac = ts["dong_tac"].trim();
        let ds_clip: Vec<String> = n.clip.danh_muc().into_iter().map(|c| c.ten).collect();
        if dong_tac != "nghi" && !ds_clip.iter().any(|c| c == dong_tac) {
            return Err(sai(format!("dong_tac `{dong_tac}` không có (có: nghi, {})", ds_clip.join(", "))));
        }
        let du_an = DuAn { than: thanh, clip: (dong_tac != "nghi").then(|| dong_tac.to_string()), ..DuAn::default() };
        let mut nguoi = xuat_cli::dung_nguoi(n, du_an).map_err(loi_tu)?;
        let mut bao_cao = Self::xuat_ba(&mut nguoi, phu, (dong_tac != "nghi").then_some(dong_tac), dang_mesh, k, yc)?;
        bao_cao["canh_bao_nguon"] = json!(canh_bao_nguon);
        let chu = serde_json::to_string_pretty(&bao_cao).map_err(|e| Loi::Dia(e.to_string()))?;
        xuong_app::ghep::xuat::ghi_tep(&yc.ra["bao_cao"], chu.as_bytes(), true).map_err(Loi::Dia)?;
        let van_ban = format!(
            "khung_rs.nguoi: {} xương, {} đỉnh; mesh {} byte, vrm {} byte{}",
            bao_cao["so_xuong"], bao_cao["so_dinh"], bao_cao["byte_mesh"], bao_cao["byte_vrm"],
            canh_bao_nguon.map(|c| format!("\ncảnh báo: {c}")).unwrap_or_default()
        );
        Ok(KetQua { ra: yc.ra.clone(), van_ban, thoi_gian_ms: t0.elapsed().as_millis() })
    }
}

impl Plugin for KhungRs {
    fn ten(&self) -> &str {
        "khung_rs"
    }

    fn mo_ta(&self) -> &str {
        "người dựng hoàn toàn bằng Rust (không cần Python): thanh trượt → khung → động tác → GLB + VRM"
    }

    fn lenh(&self) -> Vec<MoTaLenh> {
        vec![Self::mo_ta_nguoi()]
    }

    fn chay(&self, lenh: &str, yc: &YeuCau) -> Result<KetQua, Loi> {
        self.tim_lenh(lenh)?;
        self.chay_nguoi(yc)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn thanh_doc_dung_va_bao_loi() {
        assert!(doc_thanh("-").unwrap().is_empty());
        let t = doc_thanh("Chiều cao=0.5; Eo=-1").unwrap();
        assert_eq!((t["Chiều cao"], t["Eo"]), (0.5, -1.0));
        assert!(doc_thanh("khong_dau_bang").is_err());
        assert!(doc_thanh("a=xyz").is_err());
        assert!(doc_thanh("=1").is_err());
        assert!(doc_thanh("a=inf").is_err());
    }

    #[test]
    fn mo_ta_co_ba_cong_ra() {
        let l = KhungRs.lenh();
        assert_eq!(l.len(), 1);
        let ra: Vec<_> = l[0].ra.iter().map(|c| (c.ten.as_str(), c.loai.as_str())).collect();
        assert_eq!(ra, [("mesh", "glb"), ("vrm", "vrm"), ("bao_cao", "json")]);
        assert!(KhungRs.tim_lenh("khong_co").is_err());
    }
}
