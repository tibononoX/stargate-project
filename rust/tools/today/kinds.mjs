// GLSL's kinds of value, and how WGSL calls them.
export const VEC = { vec2: ['float', 2], vec3: ['float', 3], vec4: ['float', 4], ivec2: ['int', 2], ivec3: ['int', 3], ivec4: ['int', 4], uvec2: ['uint', 2], uvec3: ['uint', 3], uvec4: ['uint', 4], bvec2: ['bool', 2], bvec3: ['bool', 3], bvec4: ['bool', 4] };
export const MAT = { mat2: 2, mat3: 3, mat4: 4 };
export const vecOf = (s, n) => (n === 1 ? s : `${{ float: '', int: 'i', uint: 'u', bool: 'b' }[s]}vec${n}`);
export const scalarOf = (t) => VEC[t]?.[0] ?? (MAT[t] ? 'float' : t);
export const sizeOf = (t) => VEC[t]?.[1] ?? 1;
export const SAMPLER = /^[iu]?sampler(2D|3D|Cube|2DArray)(Shadow)?$/;
export const SCALAR = new Set(['float', 'int', 'uint', 'bool']);

export const wgslType = (t) => {
  if (t in VEC) return VEC[t][0] === 'bool' ? `vec${VEC[t][1]}<bool>` : `vec${VEC[t][1]}${{ float: 'f', int: 'i', uint: 'u' }[VEC[t][0]]}`;
  if (t in MAT) return `mat${MAT[t]}x${MAT[t]}f`;
  return { float: 'f32', int: 'i32', uint: 'u32', bool: 'bool' }[t] ?? t;
};
