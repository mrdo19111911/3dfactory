//! Kiểm bufferView và accessor (kể cả phần THƯA) nằm gọn trong bộ đệm, và kiểu thành phần đúng với chỗ dùng,
//! TRƯỚC khi đọc bất cứ thứ gì: crate gltf có `unreachable!`/`debug_assert!` khi kiểu sai, trừ tràn khi
//! count = 0, và không kiểm `sparse.indices/values` nằm trong bufferView (lỗi cũ #3).
use super::Tep;
use gltf::accessor::{DataType as K, Dimensions as C};
use gltf::animation::Property;
use gltf::Semantic;

/// Trần số phần tử của accessor KHÔNG có bufferView (dữ liệu nền toàn 0): con số chỉ nằm trong JSON,
/// không bị cỡ bộ đệm chặn, nên phải có trần để file hỏng không bắt cấp phát hàng tỉ phần tử.
pub(crate) const TRAN_KHONG_VIEW: usize = 1 << 24;

pub(crate) fn kiem_tep(t: &Tep) -> Result<(), String> {
    kiem_bo_dem(t)?;
    kiem_kieu(t)
}

fn kiem_bo_dem(t: &Tep) -> Result<(), String> {
    for v in t.tai_lieu.views() {
        let dai = t.bo_dem.get(v.buffer().index()).map(|d| d.0.len()).unwrap_or(0);
        if v.offset().checked_add(v.length()).is_none_or(|cuoi| cuoi > dai) {
            return Err(format!("bufferView {} vượt ra ngoài bộ đệm", v.index()));
        }
    }
    for a in t.tai_lieu.accessors() {
        // count = 0 làm bộ đọc của crate gltf trừ tràn (count − 1); glTF bắt buộc count ≥ 1.
        if a.count() == 0 {
            return Err(format!("accessor {} có count = 0 (glTF yêu cầu ≥ 1)", a.index()));
        }
        match a.view() {
            Some(v) => trong_view(&v, a.offset(), a.count(), a.size())
                .map_err(|e| format!("accessor {} vượt ra ngoài bufferView{e}", a.index()))?,
            None if a.count() > TRAN_KHONG_VIEW => {
                return Err(format!("accessor {} không có bufferView mà count = {} (trần {TRAN_KHONG_VIEW})", a.index(), a.count()));
            }
            None => {}
        }
        if let Some(s) = a.sparse() {
            kiem_thua(t, &a, &s).map_err(|e| format!("accessor {} (phần thưa): {e}", a.index()))?;
        }
    }
    Ok(())
}

/// `so` phần tử cỡ `co` byte từ `lech`, bước = stride của view (≥ `co`) hoặc `co`, nằm trọn trong view.
fn trong_view(v: &gltf::buffer::View, lech: usize, so: usize, co: usize) -> Result<(), String> {
    let buoc = v.stride().unwrap_or(co);
    if buoc < co {
        return Err(format!(" {}: byteStride {buoc} nhỏ hơn cỡ phần tử {co}", v.index()));
    }
    let cuoi = so.checked_sub(1).and_then(|n| n.checked_mul(buoc)).and_then(|x| x.checked_add(lech)).and_then(|x| x.checked_add(co));
    match cuoi {
        Some(c) if c <= v.length() => Ok(()),
        _ => Err(format!(" {} (lệch {lech}, {so} phần tử × bước {buoc}, view dài {})", v.index(), v.length())),
    }
}

/// Phần thưa: 1 ≤ count thưa ≤ count; chỉ số và giá trị nằm trọn trong view; chỉ số < count, tăng ngặt.
fn kiem_thua(t: &Tep, a: &gltf::Accessor, s: &gltf::accessor::sparse::Sparse) -> Result<(), String> {
    let n = s.count();
    if n == 0 || n > a.count() {
        return Err(format!("count thưa = {n}, phải trong 1..={}", a.count()));
    }
    let (ci, gt) = (s.indices(), s.values());
    let co = ci.index_type().size();
    trong_view(&ci.view(), ci.offset(), n, co).map_err(|e| format!("chỉ số thưa vượt ra ngoài bufferView{e}"))?;
    trong_view(&gt.view(), gt.offset(), n, a.size()).map_err(|e| format!("giá trị thưa vượt ra ngoài bufferView{e}"))?;
    // View nằm trong bộ đệm (đã kiểm) và đoạn chỉ số nằm trong view (vừa kiểm) → cắt lát an toàn.
    let v = ci.view();
    let bo = t.bo_dem.get(v.buffer().index()).ok_or("thiếu bộ đệm của chỉ số thưa")?;
    let du = &bo.0[v.offset() + ci.offset()..v.offset() + v.length()];
    let buoc = v.stride().unwrap_or(co);
    let mut truoc: Option<usize> = None;
    for k in 0..n {
        let b = &du[k * buoc..k * buoc + co];
        let i = match co {
            1 => b[0] as usize,
            2 => u16::from_le_bytes([b[0], b[1]]) as usize,
            _ => u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize,
        };
        if i >= a.count() {
            return Err(format!("chỉ số thưa {i} ≥ count {}", a.count()));
        }
        if let Some(p) = truoc.filter(|&p| i <= p) {
            return Err(format!("chỉ số thưa phải tăng ngặt (gặp {i} sau {p})"));
        }
        truoc = Some(i);
    }
    Ok(())
}

/// Accessor `a` phải có kiểu thành phần trong `dt` và số thành phần `c`.
fn dung(a: &gltf::Accessor, dt: &[K], c: C, vat: &str) -> Result<(), String> {
    if dt.contains(&a.data_type()) && a.dimensions() == c {
        return Ok(());
    }
    Err(format!("accessor {} dùng cho {vat} có kiểu {:?} {:?}, cần {dt:?} {c:?}", a.index(), a.data_type(), a.dimensions()))
}

/// Kiểu của mọi accessor mà bộ đọc dùng tới (lưới, skin, hoạt ảnh).
fn kiem_kieu(t: &Tep) -> Result<(), String> {
    for m in t.tai_lieu.meshes() {
        for p in m.primitives() {
            for (s, a) in p.attributes() {
                match s {
                    Semantic::Positions | Semantic::Normals => dung(&a, &[K::F32], C::Vec3, "POSITION/NORMAL")?,
                    Semantic::Tangents => dung(&a, &[K::F32], C::Vec4, "TANGENT")?,
                    Semantic::TexCoords(_) => dung(&a, &[K::F32, K::U8, K::U16], C::Vec2, "TEXCOORD")?,
                    Semantic::Joints(_) => dung(&a, &[K::U8, K::U16], C::Vec4, "JOINTS")?,
                    Semantic::Weights(_) => dung(&a, &[K::F32, K::U8, K::U16], C::Vec4, "WEIGHTS")?,
                    _ => {}
                }
            }
            if let Some(a) = p.indices() {
                dung(&a, &[K::U8, K::U16, K::U32], C::Scalar, "chỉ số tam giác")?;
            }
            for mt in p.morph_targets() {
                for a in [mt.positions(), mt.normals(), mt.tangents()].into_iter().flatten() {
                    dung(&a, &[K::F32], C::Vec3, "nút gạt")?;
                }
            }
        }
    }
    for s in t.tai_lieu.skins() {
        if let Some(a) = s.inverse_bind_matrices() {
            dung(&a, &[K::F32], C::Mat4, "inverseBindMatrices")?;
        }
    }
    let so_nguyen = [K::F32, K::I8, K::U8, K::I16, K::U16];
    for h in t.tai_lieu.animations() {
        for k in h.channels() {
            let s = k.sampler();
            dung(&s.input(), &[K::F32], C::Scalar, "mốc thời gian")?;
            let o = s.output();
            match k.target().property() {
                Property::Translation | Property::Scale => dung(&o, &[K::F32], C::Vec3, "translation/scale")?,
                Property::Rotation => dung(&o, &so_nguyen, C::Vec4, "rotation")?,
                Property::MorphTargetWeights => dung(&o, &so_nguyen, C::Scalar, "weights")?,
            }
        }
    }
    Ok(())
}
