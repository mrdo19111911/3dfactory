//! Kề đỉnh dạng CSR: các đỉnh nối cạnh với đỉnh `i` là `ke[con_tro[i]..con_tro[i+1]]` (tăng dần, không lặp).

/// Dựng kề đỉnh từ tam giác và số đỉnh `n`. Trả `(con_tro (n+1), ke)`. Chỉ số tam giác phải < n (không thì
/// panic). Đỉnh không thuộc tam giác nào có hàng rỗng.
pub fn ke_dinh(tam: &[[u32; 3]], n: usize) -> (Vec<u32>, Vec<u32>) {
    let mut ds: Vec<Vec<u32>> = vec![Vec::new(); n];
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if a != b {
                ds[a as usize].push(b);
                ds[b as usize].push(a);
            }
        }
    }
    let mut con_tro = Vec::with_capacity(n + 1);
    let mut ke = Vec::new();
    con_tro.push(0);
    for mut v in ds {
        v.sort_unstable();
        v.dedup();
        ke.extend(v);
        con_tro.push(ke.len() as u32);
    }
    (con_tro, ke)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn hai_tam_giac() {
        let (c, k) = ke_dinh(&[[0, 1, 2], [0, 2, 3]], 5);
        let cua = |i: usize| &k[c[i] as usize..c[i + 1] as usize];
        assert_eq!(cua(0), &[1, 2, 3]);
        assert_eq!(cua(1), &[0, 2]);
        assert_eq!(cua(3), &[0, 2]);
        assert!(cua(4).is_empty());
    }

    /// LOI-2.5: so vét cạn 100 % trên `nhan_vat_gia` (+ tam giác suy biến và 2 đỉnh lẻ).
    #[test]
    fn vet_can_nguoi_gia() {
        let nv = crate::gia::nhan_vat_gia(12, 25);
        let n = nv.dinh.len() + 2;
        let mut tam = nv.tam.clone();
        tam.extend([[0, 0, 5], [7, 7, 7], [3, 40, 3]]);
        let (c, k) = ke_dinh(&tam, n);
        assert_eq!(c.len(), n + 1);
        for i in 0..n as u32 {
            let mut vc: Vec<u32> = tam.iter().filter(|t| t.contains(&i)).flatten().copied().filter(|&j| j != i).collect();
            vc.sort_unstable();
            vc.dedup();
            assert_eq!(&k[c[i as usize] as usize..c[i as usize + 1] as usize], vc.as_slice(), "đỉnh {i}");
        }
    }
}
