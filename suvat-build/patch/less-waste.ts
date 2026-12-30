import type * as THREE from "three";
import type { SunLight } from "three/addons/lights/SunLight.js";

/*
 * The same picture for less work. Added for SUVAT, December 2026. Not part of LibreCorsa.
 *
 * The sun's shadows are two layers: a sharp one round the car, and one for the circuit out to the distance. Both were
 * drawn again from nothing every frame, though stands, trees and barriers do not move. The distant layer is now drawn
 * every other frame. In between, its picture and the place it was drawn from are both kept, so a shadow never slides:
 * at most it is a 60th of a second old. The sharp one, with the car in it, is still drawn every frame.
 */
interface Inside {
  _viewportCount: number;
  _cameras: THREE.OrthographicCamera[];
  _matrices: THREE.Matrix4[];
  _frustums: THREE.Frustum[];
  map: THREE.WebGLRenderTarget | null;
  mapSize: THREE.Vector2;
  updateMatrices(light: THREE.Light, camera?: THREE.Camera): void;
}

export function restFarShadows(light: SunLight): void {
  const shadow = light.shadow as unknown as Inside;
  const work = shadow.updateMatrices.bind(shadow);
  let odd = false;
  let first = true;
  let mapSeen: unknown = null;
  let sizeSeen = 0;
  const eye = [NaN, NaN, NaN, NaN, NaN, NaN];
  /** The camera cut to somewhere else, or swung round fast: the kept layer would be of the wrong place */
  const jumped = (m: ArrayLike<number>) => {
    const moved = Math.hypot(m[12] - eye[0], m[13] - eye[1], m[14] - eye[2]);
    const facing = m[8] * eye[3] + m[9] * eye[4] + m[10] * eye[5];
    for (let i = 0; i < 3; i++) { eye[i] = m[12 + i]; eye[3 + i] = m[8 + i]; }
    return !(moved < 6 && facing > 0.997);
  };
  // three asks how many layers to draw, then works out where from, then (for the surfaces) how many there are to read: only
  // the first of those may hear "one", and only in the frame's main view
  let armed = false;
  Object.defineProperty(shadow, "getViewportCount", { configurable: true, value: () => (armed && odd ? 1 : 2) });
  Object.assign(shadow, {
    updateMatrices(l: THREE.Light, camera?: THREE.Camera) {
      const rest = armed && odd;
      armed = false;
      if (shadow.map) shadow.map.scissorTest = false;
      if (!rest) return work(l, camera);
      const cam = shadow._cameras[1];
      const mat = shadow._matrices[1];
      const fru = shadow._frustums[1];
      shadow._cameras[1] = spare.cam ??= cam.clone();
      shadow._matrices[1] = spare.mat ??= mat.clone();
      shadow._frustums[1] = spare.fru ??= fru.clone();
      work(l, camera);
      shadow._cameras[1] = cam;
      shadow._matrices[1] = mat;
      shadow._frustums[1] = fru;
    },
  });
  const spare: { cam?: THREE.OrthographicCamera; mat?: THREE.Matrix4; fru?: THREE.Frustum } = {};
  turn = (camera) => {
    const map = shadow.map;
    const fresh = first || !map || map !== mapSeen || shadow.mapSize.x !== sizeSeen || jumped(camera.matrixWorld.elements);
    first = false;
    mapSeen = map;
    sizeSeen = shadow.mapSize.x;
    odd = !fresh && !odd;
    armed = true;
    if (!map) return;
    // On its turn off, the distant half of the map is left alone by the clear
    map.scissorTest = odd;
    map.scissor.set(0, 0, odd ? map.width / 2 : map.width, map.height);
  };
}

let turn: ((camera: THREE.Camera) => void) | null = null;
/** Once a drawn frame, before the scene is drawn */
export function nextShadowTurn(camera: THREE.Camera): void {
  camera.updateMatrixWorld();
  turn?.(camera);
}
