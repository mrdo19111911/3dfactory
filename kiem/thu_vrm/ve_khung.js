// Kiểm 6: vẽ một khung nhìn chính diện, camera căn theo hộp bao.
import { WebGLRenderer, PerspectiveCamera, Scene, Color, AmbientLight, DirectionalLight } from 'three';
import { cap_nhat_xuong, chup_luoi, hop_bao } from './luoi.js';

const R = 512, C = 768, FOV = 30;

export function ve_khung(vrm) {
  const renderer = new WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.setSize(R, C);
  document.getElementById('khung').appendChild(renderer.domElement);
  const canh = new Scene();
  canh.background = new Color(0x3a3f4a);
  canh.add(new AmbientLight(0xffffff, 1.2));
  const den = new DirectionalLight(0xffffff, 2.0);
  den.position.set(1, 2, 3);
  canh.add(den);
  canh.add(vrm.scene);
  vrm.update(0);
  cap_nhat_xuong(vrm);
  const hb = hop_bao(chup_luoi(vrm));
  const tam = hb.min.map((m, k) => (m + hb.max[k]) / 2);
  const cam = new PerspectiveCamera(FOV, R / C, 0.05, 100);
  const cao = Math.max(hb.cao_y, hb.rong_x * C / R);
  const xa = (cao / 2) / Math.tan((FOV / 2) * Math.PI / 180) * 1.15;
  cam.position.set(tam[0], tam[1], tam[2] + xa);
  cam.lookAt(tam[0], tam[1], tam[2]);
  renderer.render(canh, cam);
  const gl = renderer.getContext();
  return { rong: R, cao: C, gl: gl.getParameter(gl.VERSION), so_goi_ve: renderer.info.render.calls,
    so_tam_giac: renderer.info.render.triangles, camera_xa_m: xa, dat: renderer.info.render.calls > 0 };
}
