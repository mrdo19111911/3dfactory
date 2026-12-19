//! Gỡ một phần lưới khỏi tệp đã đọc (đồ lót, bộ áo nằm sẵn trong tệp) để lần xuất lại không ghi chúng hai lần:
//! bỏ tam giác, bỏ đỉnh chỉ phần bị gỡ dùng, bỏ nhóm rỗng, vật liệu không còn nhóm nào dùng và ảnh không còn vật liệu nào dùng.
use super::do_lot_glb::da_con;
use xuong_glb::kieu::KetQuaDoc;

/// Giữ các phần tử có chỉ số trong `dung` (tăng dần, không trùng); trả chỉ số mới theo chỉ số cũ (phần tử bỏ: u32::MAX).
fn giu<T: Clone>(v: &mut Vec<T>, dung: &[u32]) -> Vec<u32> {
    let mut moi = vec![u32::MAX; v.len()];
    dung.iter().zip(0..).for_each(|(&i, k)| moi[i as usize] = k);
    *v = dung.iter().map(|&i| v[i as usize].clone()).collect();
    moi
}

/// Các chỉ số (tăng dần) có cờ.
fn co(c: &[bool]) -> Vec<u32> {
    (0..c.len() as u32).filter(|&i| c[i as usize]).collect()
}

/// Gỡ tam giác có `la[t]` khỏi `kq`. Nhóm phải phủ liền mọi tam giác (bộ đọc tạo mỗi primitive một nhóm).
pub fn go_bo(kq: &mut KetQuaDoc, la: &[bool]) {
    let nv = &mut kq.nhan_vat;
    // đỉnh không tam giác nào dùng từ trước (da bị áo che lúc xuất) vẫn giữ: chỉ bỏ đỉnh mà CHỈ phần bị gỡ dùng
    let mut dung = [vec![false; nv.dinh.len()], vec![false; nv.dinh.len()]];
    nv.tam.iter().zip(la).for_each(|(t, &l)| t.iter().for_each(|&i| dung[usize::from(l)][i as usize] = true));
    let giu_dinh: Vec<bool> = dung[0].iter().zip(&dung[1]).map(|(&g, &b)| g || !b).collect();
    let ds = co(&giu_dinh);
    let moi = giu(&mut nv.dinh, &ds);
    nv.uv.iter_mut().for_each(|v| drop(giu(v, &ds)));
    nv.phap.iter_mut().for_each(|v| drop(giu(v, &ds)));
    nv.da = nv.da.as_ref().map(|d| da_con(d, &ds));
    for h in &mut nv.hinh {
        let (c, d) = h.chi_so.iter().zip(&h.delta).filter(|x| giu_dinh[*x.0 as usize]).map(|(&i, &d)| (moi[i as usize], d)).unzip();
        (h.chi_so, h.delta) = (c, d);
    }
    let (tam, nhom) = (std::mem::take(&mut nv.tam), std::mem::take(&mut nv.nhom));
    for g in nhom {
        let dau = nv.tam.len() as u32;
        let r = g.tam.start as usize..g.tam.end as usize;
        nv.tam.extend(r.filter(|&t| !la[t]).map(|t| tam[t].map(|i| moi[i as usize])));
        if nv.tam.len() as u32 > dau {
            nv.nhom.push(xuong_kieu::kieu::NhomLuoi { tam: dau..nv.tam.len() as u32, ..g });
        }
    }
    let mut vl = vec![false; kq.vat_lieu.len()];
    nv.nhom.iter().for_each(|g| vl[g.vat_lieu as usize] = true);
    let moi_vl = giu(&mut kq.vat_lieu, &co(&vl));
    nv.nhom.iter_mut().for_each(|g| g.vat_lieu = moi_vl[g.vat_lieu as usize]);
    let mut anh = vec![false; kq.anh.len()];
    for v in &kq.vat_lieu {
        [v.anh_mau, v.anh_phap, v.anh_kim_nham].into_iter().flatten().for_each(|a| anh.get_mut(a as usize).into_iter().for_each(|x| *x = true));
    }
    let moi_anh = giu(&mut kq.anh, &co(&anh));
    for v in &mut kq.vat_lieu {
        for a in [&mut v.anh_mau, &mut v.anh_phap, &mut v.anh_kim_nham] {
            *a = a.and_then(|i| moi_anh.get(i as usize).copied()).filter(|&i| i != u32::MAX);
        }
    }
}
