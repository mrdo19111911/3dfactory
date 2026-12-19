// Nạp .vrm bằng GLTFLoader + VRMLoaderPlugin (three-vrm thật).
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';

export async function nap_vrm(duong_dan) {
  const loader = new GLTFLoader();
  loader.register((p) => new VRMLoaderPlugin(p));
  const gltf = await loader.loadAsync(duong_dan);
  return { gltf, vrm: gltf.userData.vrm };
}
