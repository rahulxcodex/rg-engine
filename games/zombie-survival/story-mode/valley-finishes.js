import * as T from 'three';

// A shared, mipmapped tile. Red carries fine grain, green carries long broken
// machining marks and blue carries coarse deposits. No external texture fetches.
let detail;
function surfaceTile() {
  if (detail) return detail;
  const size = 256;
  const data = new Uint8Array(size * size * 4);
  let seed = 193;
  function random() {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed >>> 24;
  }
  const grain = Uint8Array.from({length: size * size}, random);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = y * size + x;
      const sample = (dx, dy) => grain[((y + dy) & 255) * size + ((x + dx) & 255)];
      let streak = 0;
      for (let j = 0; j < 24; j++) streak += sample(j, 0);
      data[4*i] = grain[i];
      data[4*i+1] = Math.min(255, Math.abs(streak / 24 - 128) * 5);
      data[4*i+2] = (grain[i] + sample(1,0) + sample(0,1) + sample(1,1)) / 4;
      data[4*i+3] = 255;
    }
  }
  detail = new T.DataTexture(data, size, size);
  detail.wrapS = detail.wrapT = T.RepeatWrapping;
  detail.magFilter = T.LinearFilter;
  detail.minFilter = T.LinearMipmapLinearFilter;
  detail.generateMipmaps = detail.needsUpdate = true;
  return detail;
}

const patterns = {
  glazing: `
    vec3 sight = inverseTransformDirection(normalize(vViewPosition), viewMatrix);
    float skyBand = smoothstep(-.18,.16,-sight.y);
    float haze = texture2D(fieldTile, fieldUV * .12).b;
    diffuseColor.rgb = mix(vec3(.016,.033,.038), vec3(.13,.21,.26), skyBand)
                     * (.86+.28*haze);
  `,
  masonry: `
    vec2 wall = vec2(fieldPos.x + fieldPos.z, fieldPos.y);
    vec3 grit = texture2D(fieldTile, wall * .19).rgb;
    float runoff = texture2D(fieldTile, wall * vec2(.075,.005)).b;
    float risingDamp = 1. - smoothstep(.08, 1.24, fieldPos.y + (runoff-.5)*1.6);
    float stain = smoothstep(.54,.78,runoff) * (.25+.75*grit.r);
    diffuseColor.rgb *= ( .92 + .16*grit.b - .19*stain )
                      * mix(vec3(1.), vec3(.55,.57,.48), risingDamp);
    fieldRoughness = -.19*risingDamp;
  `,
  roofing: `
    vec2 roof = fieldPos.xz + fieldPos.y * vec2(.13,.37);
    float lichen = smoothstep(.54,.76,texture2D(fieldTile, roof*.036).b);
    float fleck = texture2D(fieldTile, roof*.29).r;
    diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.17,.19,.095), .46*lichen*fleck);
    fieldRoughness = .18*lichen;
  `,
  gun: `
    vec3 grain = texture2D(fieldTile, fieldUV * 6.0).rgb;
    float scuff = smoothstep(.57, .94, grain.g);
    diffuseColor.rgb *= .88 + .24 * grain.r;
    diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.48,.50,.49), .28 * scuff);
    fieldRoughness = .20 * (grain.r - .5) - .17 * scuff;
  `,
  paint: `
    vec3 dirt = texture2D(fieldTile, fieldUV * .37).rgb;
    float mud = 1.0 - smoothstep(.15, .84, fieldPos.y + .55 * (dirt.b - .5));
    float flecks = smoothstep(.66, .85, dirt.r);
    float dust = mud * (.36 + .46 * flecks) + .09 * dirt.b;
    diffuseColor.rgb = mix(diffuseColor.rgb, vec3(.19,.135,.085), dust);
    fieldRoughness = .48 * dust;
  `,
  bark: `
    vec3 bark = texture2D(fieldTile, fieldUV.yx * vec2(.13,.54)).rgb;
    float moss = 1.0 - smoothstep(.1, 1.65, fieldPos.y + 1.4 * (bark.b - .5));
    diffuseColor.rgb *= (.99 - .35 * bark.g) * mix(vec3(1.), vec3(.49,.68,.36), moss);
  `,
  crown: `
    float sun = smoothstep(.22, .96, fieldPos.y / crownHeight);
    float leafTone = texture2D(fieldTile, fieldUV * .046).b;
    diffuseColor.rgb *= mix(vec3(.52,.64,.65), vec3(1.32,1.21,.94), sun)
                      * (.79 + .42 * leafTone);
  `,
};

function applyPattern(m, kind, height = 1) {
  m.customProgramCacheKey = () => 'valley-' + kind;
  m.onBeforeCompile = shader => {
    shader.uniforms.fieldTile = { value: surfaceTile() };
    shader.uniforms.crownHeight = { value: height };
    // Bind-space coordinates keep wear attached through reloads and wheel motion.
    const car = kind === 'paint';
    const building = kind === 'masonry' || kind === 'roofing';
    shader.vertexShader = 'varying vec3 fieldPos;\n' + (car ? 'attribute vec3 restPoint;\n' : '') +
      shader.vertexShader.replace('#include <begin_vertex>', `#include <begin_vertex>
        fieldPos = ${car ? 'restPoint' : 'position'};
        ${building ? 'fieldPos.xz += modelMatrix[3].xz;' : ''}`);
    shader.fragmentShader = `
      uniform sampler2D fieldTile;
      uniform float crownHeight;
      varying vec3 fieldPos;
    ` + shader.fragmentShader.replace('#include <map_fragment>', `#include <map_fragment>
      vec2 fieldUV = fieldPos.zy + fieldPos.x * vec2(.71,.29);
      float fieldRoughness = 0.;
      ${patterns[kind]}`).replace('#include <roughnessmap_fragment>', `#include <roughnessmap_fragment>
      roughnessFactor = clamp(roughnessFactor + fieldRoughness, .12, 1.);`);
  };
}

export function finishAsset(scene, name, weapon) {
  const vehicle = ['hatchback','van','pickup'].includes(name);
  const tree = name === 'pine' || name === 'birch';
  const catalog = name === 'catalog' || /^districts\/(homes_shared|district_)/.test(name);
  const building = catalog || ['clinic','cottage','relay'].includes(name)
    || /^districts\/(BLDG_|[A-L][0-9]+$)/.test(name);
  if (!vehicle && !tree && !weapon && !building) return;
  scene.updateMatrixWorld(true);
  scene.traverse(node => {
    if (!node.isMesh) return;
    const m = node.material;
    if (building) {
      // Catalog window panes sit over solid walls. Keep actual interiors transparent.
      if (catalog && m.name === 'P7_Glass_Clear') {
        m.transparent = false;
        m.opacity = 1;
        m.depthWrite = true;
        if (m.isMeshPhysicalMaterial) m.transmission = 0;
        applyPattern(m,'glazing');
      } else if (/roof|slate_roof|corrugated/i.test(m.name)) applyPattern(m,'roofing');
      else if (/plaster|brick|concrete|limestone|masonry|stone_wall/i.test(m.name)) applyPattern(m,'masonry');
    } else if (tree) {
      if (/Bark/.test(m.name)) applyPattern(m, 'bark');
      if (/Leaves|Needles/.test(m.name)) applyPattern(m, 'crown', name === 'pine' ? 12.87 : 9.28);
    } else if (vehicle) {
      if (/Glass/.test(m.name)) {
        m.roughness = .14;
        m.envMapIntensity = 1.35;
      } else if (/CarPaint|FleetRailBlue|FleetSafetyOrange|CarTrim|FleetTrim|AlloyRim|FleetSteel/.test(m.name)) {
        // Shared GLB geometry may have different rest transforms on each door.
        const geometry = node.geometry = node.geometry.clone();
        geometry.setAttribute('restPoint', geometry.attributes.position.clone().applyMatrix4(node.matrixWorld));
        if (/Paint|RailBlue|SafetyOrange/.test(m.name)) {
          m.metalness = .32;
          m.roughness = .36;
        }
        applyPattern(m, 'paint');
      }
    } else if (/steel|gunmetal|service_pistol|brass|copper|ceramic|enamel|ochre/i.test(m.name)) {
      if (/steel|gunmetal/i.test(m.name)) {
        m.metalness = .82;
        m.roughness = /parked|blued/i.test(m.name) ? .48 : .34;
      }
      applyPattern(m, 'gun');
    }
  });
}
