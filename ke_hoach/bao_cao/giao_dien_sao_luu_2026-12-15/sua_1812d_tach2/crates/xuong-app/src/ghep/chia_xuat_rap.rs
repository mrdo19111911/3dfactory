//! Ráp nhân vật đã chia từ các bảng của `chia_xuat`: đỉnh cũ giữ chỉ số và từng bit, đỉnh mới nối cuối theo thứ tự nguồn;
//! tam giác giữ thứ tự gốc (con của một tam giác đứng liền nhau) nên khoảng tam giác của nhóm chỉ cần đếm lại.
use super::DaLap;
use crate::ghep::chia_da::noi_suy_da;
use crate::ghep::chia_hinh::{delta_dinh_moi, BoNho};
use xuong_kieu::kieu::{Da, Hinh, NhanVat, NhomLuoi, Vec3};

pub(super) fn rap(nv: &NhanVat, ds: &[DaLap]) -> Result<NhanVat, String> {
    let lat = |d: &DaLap| d.nguon.lo as usize..d.nguon.hi as usize;
    let mut dinh = nv.dinh.clone();
    let mut phap = nv.phap.clone();
    // vị trí nghỉ (gốc + mới) của từng nguồn: dùng làm mốc cho nút gạt
    let mut nghi = Vec::with_capacity(ds.len());
    for d in ds {
        let n = d.bang.so_dinh_goc as usize;
        let (mut vt, mut ph) = (Vec::new(), Vec::new());
        let p_goc = nv.phap.as_ref().map_or(&[][..], |p| &p[lat(d)]);
        d.bang.dat_dinh(&nv.dinh[lat(d)], p_goc, &mut vt, &mut ph);
        dinh.extend_from_slice(&vt[n..]);
        if let Some(p) = &mut phap {
            p.extend_from_slice(&ph[n..]);
        }
        nghi.push(vt);
    }
    let uv = nv.uv.as_ref().map(|uv| {
        let mut ra = uv.clone();
        for d in ds {
            let n = d.bang.so_dinh_goc as usize;
            ra.extend_from_slice(&d.bang.noi_suy(&uv[lat(d)], |a, b| (*a + *b) * 0.5)[n..]);
        }
        ra
    });
    let (tam, nhom) = rap_tam(nv, ds);
    Ok(NhanVat {
        ten: nv.ten.clone(),
        dinh,
        tam,
        uv,
        phap,
        nhom,
        khung: nv.khung.clone(),
        da: nv.da.as_ref().map(|da| rap_da(da, ds)),
        hinh: rap_hinh(nv, ds, &nghi)?,
        ghi_chu: nv.ghi_chu.clone(),
    })
}

/// Tam giác mới theo thứ tự gốc + nhóm với khoảng đếm lại.
fn rap_tam(nv: &NhanVat, ds: &[DaLap]) -> (Vec<[u32; 3]>, Vec<NhomLuoi>) {
    const KHONG: usize = usize::MAX;
    let mut cua = vec![KHONG; nv.tam.len()];
    for (s, d) in ds.iter().enumerate() {
        d.nguon.tam.iter().for_each(|&t| cua[t as usize] = s);
    }
    let mut con = vec![0usize; ds.len()];
    let mut thu = vec![0u32; ds.len()];
    let mut moi = Vec::with_capacity(nv.tam.len() + 1);
    let mut tam = Vec::with_capacity(nv.tam.len() + ds.iter().map(|d| d.bang.tam.len()).sum::<usize>());
    for (t, &s) in cua.iter().enumerate() {
        moi.push(tam.len() as u32);
        if s == KHONG {
            tam.push(nv.tam[t]);
            continue;
        }
        let (d, b) = (&ds[s], &ds[s].bang);
        let (n, lo) = (b.so_dinh_goc, d.nguon.lo);
        while con[s] < b.tam.len() && b.goc[con[s]] == thu[s] {
            tam.push(b.tam[con[s]].map(|v| if v < n { v + lo } else { d.dau_moi + (v - n) }));
            con[s] += 1;
        }
        thu[s] += 1;
    }
    moi.push(tam.len() as u32);
    let nhom = nv.nhom.iter().map(|g| NhomLuoi { tam: moi[g.tam.start as usize]..moi[g.tam.end as usize], ..g.clone() }).collect();
    (tam, nhom)
}

/// Da toàn nhân vật: hàng cũ chép nguyên, hàng đỉnh mới nối theo thứ tự nguồn; K = số xương/đỉnh lớn nhất của da gốc.
fn rap_da(da: &Da, ds: &[DaLap]) -> Da {
    let k = da.nhieu_nhat();
    let mut ra = da.clone();
    for d in ds {
        let (lo, hi) = (d.nguon.lo as usize, d.nguon.hi as usize);
        let (a, b) = (da.con_tro[lo], da.con_tro[hi]);
        let lat = Da {
            con_tro: da.con_tro[lo..=hi].iter().map(|&c| c - a).collect(),
            xuong: da.xuong[a as usize..b as usize].to_vec(),
            trong_so: da.trong_so[a as usize..b as usize].to_vec(),
        };
        let moi = noi_suy_da(&d.bang, &lat, k);
        let n = d.bang.so_dinh_goc as usize;
        let (goc, nen) = (moi.con_tro[n], ra.xuong.len() as u32);
        ra.xuong.extend_from_slice(&moi.xuong[goc as usize..]);
        ra.trong_so.extend_from_slice(&moi.trong_so[goc as usize..]);
        ra.con_tro.extend(moi.con_tro[n + 1..].iter().map(|&c| c - goc + nen));
    }
    ra
}

/// Nút gạt: phần đỉnh cũ chép nguyên, thêm delta đỉnh mới (cách B) của từng nguồn mà nút gạt chạm. Chia nút gạt theo luồng
/// (mỗi luồng một khúc liền, ghép lại đúng thứ tự: tất định).
fn rap_hinh(nv: &NhanVat, ds: &[DaLap], nghi: &[Vec<Vec3>]) -> Result<Vec<Hinh>, String> {
    if nv.hinh.is_empty() {
        return Ok(Vec::new());
    }
    let mot = |h: &Hinh, bo: &mut BoNho| {
        let mut r = h.clone();
        for (d, ng) in ds.iter().zip(nghi) {
            let (lo, hi) = (d.nguon.lo, d.nguon.hi);
            let (a, b) = (h.chi_so.partition_point(|&i| i < lo), h.chi_so.partition_point(|&i| i < hi));
            if a == b {
                continue;
            }
            let cs: Vec<u32> = h.chi_so[a..b].iter().map(|&i| i - lo).collect();
            let (k, dl) = delta_dinh_moi(&d.bang, &nv.dinh[lo as usize..hi as usize], ng, &cs, &h.delta[a..b], bo);
            r.chi_so.extend(k.iter().map(|&k| d.dau_moi + k));
            r.delta.extend(dl);
        }
        r
    };
    let luong = std::thread::available_parallelism().map_or(4, |n| n.get()).min(nv.hinh.len());
    let khuc = nv.hinh.len().div_ceil(luong);
    std::thread::scope(|s| {
        let tho: Vec<_> = nv
            .hinh
            .chunks(khuc)
            .map(|c| {
                let mot = &mot;
                s.spawn(move || {
                    let mut bo = BoNho::default();
                    c.iter().map(|h| mot(h, &mut bo)).collect::<Vec<_>>()
                })
            })
            .collect();
        // join HẾT trước khi gom: một luồng hỏng không để luồng khác chưa join (scope không panic lan ra)
        let kq: Vec<_> = tho.into_iter().map(|t| t.join()).collect();
        let mut ra = Vec::with_capacity(nv.hinh.len());
        for k in kq {
            ra.extend(k.map_err(|_| "chia nhỏ: tính nút gạt bị lỗi giữa chừng (luồng con hỏng)".to_string())?);
        }
        Ok(ra)
    })
}
