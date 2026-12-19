//! Nạp plugin từ thư mục (plugin hỏng thì bỏ qua, gom lời báo) và lọc lệnh hiện trong thẻ Công cụ (D27).
use std::path::{Path, PathBuf};
use std::sync::Arc;
use xuong_bang::kieu::CongCuXem;
use xuong_loi::{Cong, MoTaLenh, Plugin};
use xuong_tien_trinh::{nap_plugin, PluginTienTrinh};

/// Một lệnh hiện được.
pub(super) struct MucLenh {
    pub plugin: Arc<PluginTienTrinh>,
    pub lenh: MoTaLenh,
    /// Cổng vào glb ĐẦU TIÊN (nhận nhân vật).
    pub cong_vao: String,
    pub xem: CongCuXem,
}

/// Cổng vào glb đầu tiên, nếu lệnh hiện được theo D27: sau khi gán nhân vật vào cổng đó, không còn cổng vào bắt buộc nào.
pub(super) fn cong_nhan_vat(l: &MoTaLenh) -> Option<&Cong> {
    let i = l.vao.iter().position(|c| c.loai == "glb")?;
    let con_bat_buoc = l.vao.iter().enumerate().any(|(j, c)| j != i && !c.tuy_chon);
    (!con_bat_buoc).then(|| &l.vao[i])
}

/// Nạp mọi `<thu_muc>/<tên>/plugin.toml` (xếp theo tên thư mục). Không có thư mục ⇒ rỗng, không lỗi.
/// Trả (lệnh hiện được xếp theo `dung`, lời báo gộp của các plugin hỏng).
pub(super) fn nap(thu_muc: &Path) -> (Vec<MucLenh>, Option<String>) {
    let Ok(ds) = std::fs::read_dir(thu_muc) else { return (Vec::new(), None) };
    let mut con: Vec<PathBuf> = ds.flatten().map(|m| m.path().join("plugin.toml")).filter(|t| t.is_file()).collect();
    con.sort();
    let (mut muc, mut loi, mut ten) = (Vec::new(), Vec::new(), std::collections::BTreeSet::new());
    for tep in con {
        match nap_plugin(&tep) {
            Ok(p) if !ten.insert(p.ten().to_string()) => loi.push(format!("{}: trùng tên plugin `{}` đã nạp, bỏ qua", tep.display(), p.ten())),
            Ok(p) => them(Arc::new(p), &mut muc),
            Err(e) => loi.push(e.to_string()),
        }
    }
    muc.sort_by(|a, b| a.xem.dung.cmp(&b.xem.dung));
    let loi = (!loi.is_empty()).then(|| format!("không nạp được {} plugin: {}", loi.len(), loi.join("; ")));
    (muc, loi)
}

/// Thêm các lệnh hiện được của plugin `p`.
fn them(p: Arc<PluginTienTrinh>, muc: &mut Vec<MucLenh>) {
    for lenh in p.lenh() {
        let Some(cong) = cong_nhan_vat(&lenh) else { continue };
        let xem = CongCuXem {
            dung: format!("{}.{}", p.ten(), lenh.ten),
            mo_ta: lenh.mo_ta.clone(),
            tham_so: lenh.tham_so.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            ra_luoi: lenh.ra.iter().any(|c| c.loai == "glb"),
        };
        let cong_vao = cong.ten.clone();
        muc.push(MucLenh { plugin: p.clone(), lenh, cong_vao, xem });
    }
}
