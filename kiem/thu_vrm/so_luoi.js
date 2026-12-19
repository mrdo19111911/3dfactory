// So lệch đỉnh sau skinning (tư thế nghỉ) giữa hai .vrm cùng lưới: ?a=...&b=...  (đường dẫn từ gốc xuong/).
// Tách: (1) a so b; (2) mỗi tệp so với POSITION thô (nhân ma trận thế giới của nút mesh); thống kê theo xương trội.
import { Vector3 } from 'three';
import { nap_vrm } from './nap_vrm.js';
import { cap_nhat_xuong } from './luoi.js';

const p = new URLSearchParams(location.search);

/** Mỗi mesh: vị trí sau skinning (thế giới), vị trí thô (thế giới), xương trội mỗi đỉnh. */
function chup(vrm) {
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const ra = [], v = new Vector3();
  vrm.scene.traverse((o) => {
    if (!o.isSkinnedMesh) return;
    const pos = o.geometry.attributes.position, sk = o.geometry.attributes.skinIndex, sw = o.geometry.attributes.skinWeight;
    const n = pos.count, da = new Float32Array(n * 3), tho = new Float32Array(n * 3), troi = new Array(n);
    for (let i = 0; i < n; i++) {
      o.getVertexPosition(i, v); v.applyMatrix4(o.matrixWorld); da.set([v.x, v.y, v.z], i * 3);
      v.fromBufferAttribute(pos, i).applyMatrix4(o.matrixWorld); tho.set([v.x, v.y, v.z], i * 3);
      let k = 0;
      for (let j = 1; j < 4; j++) if (sw.getComponent(i, j) > sw.getComponent(i, k)) k = j;
      troi[i] = o.skeleton.bones[sk.getComponent(i, k)].name;
    }
    ra.push({ ten: o.name, da, tho, troi });
  });
  return ra;
}

function thong_ke(ds, troi) {
  const s = ds.slice().sort((x, y) => x - y), n = s.length, mm = (x) => +(x * 1000).toFixed(3);
  const theo = {};
  ds.forEach((d, i) => { if (d > 0.002) theo[troi[i]] = (theo[troi[i]] || 0) + 1; });
  const top = Object.entries(theo).sort((x, y) => y[1] - x[1]).slice(0, 12);
  const lon_theo = {};
  ds.forEach((d, i) => { lon_theo[troi[i]] = Math.max(lon_theo[troi[i]] || 0, d); });
  const top_lon = Object.entries(lon_theo).sort((x, y) => y[1] - x[1]).slice(0, 8).map(([k, v]) => [k, mm(v)]);
  return { n, lon_mm: mm(s[n - 1]), p99_mm: mm(s[Math.floor(n * 0.99)]), p50_mm: mm(s[n >> 1]),
    tren_2mm: ds.filter((d) => d > 0.002).length, tren_5mm: ds.filter((d) => d > 0.005).length, xuong_tren_2mm: top, xuong_lon_nhat: top_lon };
}

function so(x, y, truong_x, truong_y) {
  const ds = [], troi = [];
  x.forEach((m, k) => {
    const a = m[truong_x], b = y[k][truong_y];
    for (let i = 0; i < a.length; i += 3) { ds.push(Math.hypot(a[i] - b[i], a[i + 1] - b[i + 1], a[i + 2] - b[i + 2])); troi.push(m.troi[i / 3]); }
  });
  return thong_ke(ds, troi);
}

(async () => {
  const ket = {};
  try {
    const A = chup((await nap_vrm(p.get('a'))).vrm), B = chup((await nap_vrm(p.get('b'))).vrm);
    ket.so_mesh = [A.length, B.length];
    ket.a_so_b_sau_skinning = so(A, B, 'da', 'da');
    ket.a_da_so_tho = so(A, A, 'da', 'tho');
    ket.b_da_so_tho = so(B, B, 'da', 'tho');
    ket.a_tho_so_b_tho = so(A, B, 'tho', 'tho');
  } catch (e) { ket.loi = String(e.stack || e); }
  document.getElementById('ket_qua').textContent = JSON.stringify(ket, null, 1);
  document.title = 'XONG';
})();
