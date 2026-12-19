//! Tệp do app xuất đã MẶC SẴN bộ đồ của app (`xuong/do_mac/<id>.glb`): mở ra thì nhận bộ đó, gỡ khỏi thân và để app mặc lại
//! chính bộ ấy (`DuAn::do_mac`). Nhờ vậy đổi bộ, cởi bộ đúng như trong app, không còn hai bộ chồng nhau.
//! Nhận theo hình, không theo tên: mỗi mảnh của bộ phải là một nhóm của tệp có ĐÚNG các tam giác của mảnh (cộng một độ dời
//! đỉnh cố định), mọi đỉnh nằm sau thân. Thiếu một mảnh là không nhận bộ đó. Thân phải là lưới Antonia (`may_san_glb::nhan`)
//! cùng thứ tự xương, không thì đi đường cũ.
//! Lúc xuất, app đã ẩn da dưới áo và nâng cả người theo đế giày. Gỡ bộ thì trả lại các tam giác Antonia còn thiếu (vào nhóm
//! cùng bộ phận, xếp theo thứ tự của Antonia), tính lại pháp tuyến thân và hạ người như thân trần.
//! Đồ lót trong tệp (nhóm `vai` còn lại) đã bị áo che mất một phần: bỏ, dùng đồ lót mặc sẵn của app với màu của tệp.
use super::do_lot_glb::TEN_VAI;
use super::go_bo::go_bo;
use super::may_san_glb::{khoa, nhan};
use super::mat_mi::bo_phan_tam;
use super::vai_that::{dung_than_goc, BO};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use xuong_glb::kieu::KetQuaDoc;
use xuong_kieu::kieu::{phap_tuyen, NhanVat};

/// Bộ đồ của app nhận ra trong tệp.
pub struct MacSan {
    pub do_mac: BTreeSet<String>,
    /// Màu đồ lót trong tệp; `None` = tệp không có đồ lót.
    pub mau_lot: Option<[f32; 3]>,
    /// Phóng đều lúc xuất (`ThanTep::k`): đồ lót của app tính trên thân chia `k`.
    pub k: f32,
    /// Thân Antonia ở dáng gốc (cấp cho kho vải, khỏi dựng lại).
    pub antonia: NhanVat,
}

/// Tam giác của từng mảnh trong `xuong/do_mac/<id>.glb`.
fn manh(goc: &Path, id: &str) -> Option<Vec<Vec<[u32; 3]>>> {
    let p = goc.join("xuong").join("do_mac").join(format!("{id}.glb"));
    Some(xuong_glb::kieu::doc_bo_tep(&p).ok()?.manh.into_iter().map(|m| m.tam).collect())
}

/// Tam giác nhóm `tg` là mảnh `m` dời một số đỉnh, mọi đỉnh ≥ `n`.
fn la_manh(tg: &[[u32; 3]], m: &[[u32; 3]], n: u32) -> bool {
    let Some(o) = tg.first().zip(m.first()).and_then(|(a, b)| a[0].checked_sub(b[0])) else { return false };
    tg.len() == m.len() && tg.iter().zip(m).all(|(a, b)| a.iter().all(|&i| i >= n) && *a == b.map(|i| i + o))
}

/// Đánh dấu vào `la_nhom` các nhóm (chưa đánh dấu) của mọi bộ có đủ mảnh trong `nv`; trả id các bộ đó.
fn tim_bo(nv: &NhanVat, ds: &[(&str, Vec<Vec<[u32; 3]>>)], n: u32, la_nhom: &mut [bool]) -> BTreeSet<String> {
    let mut do_mac = BTreeSet::new();
    for (id, ms) in ds {
        let mut chon = la_nhom.to_vec();
        let du = ms.iter().all(|m| {
            let tg = |g: &xuong_kieu::kieu::NhomLuoi| &nv.tam[g.tam.start as usize..g.tam.end as usize];
            let gi = nv.nhom.iter().enumerate().position(|(gi, g)| !chon[gi] && la_manh(tg(g), m, n));
            gi.inspect(|&gi| chon[gi] = true).is_some()
        });
        if du && !ms.is_empty() {
            la_nhom.copy_from_slice(&chon);
            do_mac.insert((*id).to_string());
        }
    }
    do_mac
}

/// Nhận và gỡ bộ đồ của app trong `kq` (xem đầu tệp). `None` (và `kq` không đổi) = không có bộ nào hoặc thân lạ.
pub fn nhan_bo(kq: &mut KetQuaDoc, goc: &Path) -> Option<MacSan> {
    let ds: Vec<(&str, Vec<Vec<[u32; 3]>>)> = BO.iter().filter_map(|(id, _)| Some((*id, manh(goc, id)?))).collect();
    if tim_bo(&kq.nhan_vat, &ds, 0, &mut vec![false; kq.nhan_vat.nhom.len()]).is_empty() {
        return None;
    }
    let antonia = dung_than_goc(goc)?;
    let nv = &kq.nhan_vat;
    let ten = |nv: &NhanVat| nv.khung.xuong.iter().map(|x| x.ten.clone()).collect::<Vec<_>>();
    let t = nhan(nv, &antonia).filter(|_| ten(nv) == ten(&antonia))?;
    let mut la_nhom = vec![false; nv.nhom.len()];
    let do_mac = tim_bo(nv, &ds, antonia.dinh.len() as u32, &mut la_nhom);
    if do_mac.is_empty() {
        return None;
    }
    let vai = |gi: usize| kq.vat_lieu.get(nv.nhom[gi].vat_lieu as usize).filter(|v| !la_nhom[gi] && v.ten == TEN_VAI);
    let mau_lot = (0..nv.nhom.len()).find_map(vai).map(|v| [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2]]);
    let mut la = vec![false; nv.tam.len()];
    for (_, g) in nv.nhom.iter().enumerate().filter(|(gi, _)| la_nhom[*gi] || vai(*gi).is_some()) {
        la[g.tam.start as usize..g.tam.end as usize].fill(true);
    }
    go_bo(kq, &la);
    tra_da(&mut kq.nhan_vat, &antonia);
    super::xuat::nang(&mut kq.nhan_vat, -t.t.y);
    Some(MacSan { do_mac, mau_lot, k: t.k, antonia })
}

/// Trả lại các tam giác Antonia (`a`) mà thân tệp thiếu, vào nhóm cùng bộ phận (không có thì nhóm da); mọi nhóm thân xếp
/// theo thứ tự của Antonia; tính lại pháp tuyến của `n` đỉnh thân.
fn tra_da(nv: &mut NhanVat, a: &NhanVat) {
    let (n, so_tam) = (a.dinh.len(), a.tam.len());
    let so: HashMap<[u32; 3], usize> = a.tam.iter().enumerate().map(|(i, t)| (khoa(t), i)).collect();
    let mut co = vec![false; so_tam];
    let (mut than, mut bp) = (HashMap::new(), HashMap::new());
    for (gi, g) in nv.nhom.iter().enumerate() {
        let tg = &nv.tam[g.tam.start as usize..g.tam.end as usize];
        let Some(ds) = tg.iter().map(|t| so.get(&khoa(t)).copied()).collect::<Option<Vec<usize>>>() else { continue };
        ds.iter().for_each(|&i| co[i] = true);
        if let Some(b) = ds.first().and_then(|&i| bo_phan_tam(i, so_tam)) {
            bp.entry(b).or_insert(gi);
        }
        than.insert(gi, ds);
    }
    for i in (0..so_tam).filter(|&i| !co[i]) {
        if let Some(gi) = bo_phan_tam(i, so_tam).and_then(|b| bp.get(&b).or(bp.get(&0))) {
            than.get_mut(gi).expect("nhóm thân").push(i);
        }
    }
    let cu = std::mem::take(&mut nv.tam);
    for (gi, g) in nv.nhom.iter_mut().enumerate() {
        let dau = nv.tam.len() as u32;
        match than.get_mut(&gi) {
            Some(ds) => {
                ds.sort_unstable();
                nv.tam.extend(ds.iter().map(|&i| a.tam[i]));
            }
            None => nv.tam.extend_from_slice(&cu[g.tam.start as usize..g.tam.end as usize]),
        }
        g.tam = dau..nv.tam.len() as u32;
    }
    if let Some(ph) = nv.phap.as_mut().filter(|p| p.len() >= n) {
        let tam: Vec<[u32; 3]> = nv.tam.iter().filter(|t| t.iter().all(|&i| (i as usize) < n)).copied().collect();
        let mut p = Vec::new();
        phap_tuyen(&nv.dinh[..n], &tam, &mut p);
        ph[..n].copy_from_slice(&p);
    }
}
