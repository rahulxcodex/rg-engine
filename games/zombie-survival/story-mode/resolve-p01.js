import * as T from 'three';
import { FullScreenQuad } from 'three/addons/postprocessing/Pass.js';
import { FXAAShader } from 'three/addons/shaders/FXAAShader.js';

// Keep history in linear space. Alpha stores previous device depth.
const vertexShader = `varying vec2 vUv;
void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}`;
const fragmentShader = `
#include <packing>
varying vec2 vUv;
uniform sampler2D frame,depthTex,history,shadowTex;
uniform mat4 inverseVP,previousVP,lightVP;
uniform vec2 pixel;
uniform vec3 eye,pond;
uniform float valid,day,seconds,scatter;
vec3 positionAt(vec2 uv,float depth){
  vec4 h=inverseVP*vec4(vec3(uv,depth)*2.-1.,1.);
  return h.xyz/h.w;
}
float occlusion(vec2 uv,vec3 p,vec3 n,float radius){
  vec3 delta=positionAt(uv,texture2D(depthTex,uv).r)-p;
  float d=length(delta);
  return max(0.,dot(n,delta)/max(d,.0001)-.12)*(1.-smoothstep(radius*.5,radius,d));
}
void main(){
  vec2 uv=vUv;
  float depth=texture2D(depthTex,uv).r;
  // Reconstruct camera-relative coordinates to avoid subtracting two
  // kilometre-scale positions when computing centimetre-scale contacts.
  vec3 ray=positionAt(uv,depth),p=eye+ray;
  vec3 n=normalize(cross(dFdx(ray),dFdy(ray)));
  vec3 c=texture2D(frame,uv).rgb;
  vec3 lo=c,hi=c;
  float ao=0.;
  float radius=clamp(length(ray)*pixel.y*6.,.035,.24);
  for(int i=0;i<4;i++){
    float a=float(i)*1.5707963;
    vec2 stepUV=pixel*vec2(cos(a),sin(a));
    vec3 sampleColor=texture2D(frame,uv+stepUV).rgb;
    lo=min(lo,sampleColor);hi=max(hi,sampleColor);
    // Bilateral gather rejects discontinuities before averaging contacts.
    ao+=occlusion(uv+stepUV,ray,n,radius)+occlusion(uv+2.*stepUV,ray,n,radius);
  }
  if(depth<1.)c*=1.-min(.34,ao*.105);
  // Intersect the drainage basin before the first opaque surface.
  if(ray.y<-.001 && eye.y>pond.y){
    float t=(pond.y-eye.y)/ray.y;
    vec3 q=eye+t*ray;
    float shore=1.-length((q.xz-pond.xz)/vec2(3.6,2.6));
    if(t<1. && shore>0.){
      float metres=min(pond.y-p.y,shore*.34);
      vec2 warp=vec2(sin(q.z*8.+seconds),cos(q.x*6.+seconds))*.003;
      vec2 refractUV=uv+warp;
      if(texture2D(depthTex,refractUV).r<depth-.0002)refractUV=uv;
      vec3 water=mix(texture2D(frame,refractUV).rgb,vec3(.025,.12,.13)*(.15+day),1.-exp(-metres*6.));
      vec3 reflected=mix(vec3(.04,.08,.13),vec3(.55,.68,.8),day);
      water=mix(water,reflected,.08+.78*pow(1.-abs(normalize(ray).y),5.));
      water+=.17*(1.-smoothstep(.01,.05,metres))*(.5+.5*sin(q.x*22.+seconds));
      c=mix(c,water,smoothstep(0.,.016,metres));
    }
  }
  // Current-frame shadow march ends at scene depth, including closed doors.
  float lit=0.;
  for(int i=0;i<8;i++){
    vec3 q=eye+normalize(ray)*min(length(ray),36.)*((float(i)+.5)/8.);
    vec3 s=(lightVP*vec4(q,1.)).xyz;
    if(all(greaterThan(s,vec3(0.))) && all(lessThan(s,vec3(1.))))
      lit+=step(s.z-.0001,unpackRGBAToDepth(texture2D(shadowTex,s.xy)));
  }
  c+=vec3(1.,.89,.72)*lit*scatter*min(length(ray),36.)*.00032;
  vec4 prev=previousVP*vec4(p,1.);
  vec3 old=prev.xyz/max(.0001,prev.w)*.5+.5;
  if(valid>.5 && prev.w>0. && distance(old.xy,uv)<.015 && all(greaterThan(old.xy,vec2(0.))) && all(lessThan(old.xy,vec2(1.)))){
    vec4 h=texture2D(history,old.xy);
    if(abs(h.a-old.z)<.0006 && distance(h.rgb,c)<.14)
      c=mix(c,clamp(h.rgb,lo,hi),.32);
  }
  gl_FragColor=vec4(c,depth);
}`;

export function resolve(renderer, scene, camera, lights, world, low) {
  renderer.toneMapping = T.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.06;
  let { width, height } = renderer.domElement;
  const hdr = !low && renderer.extensions.has('EXT_color_buffer_float');
  const target = () =>
    new T.WebGLRenderTarget(width, height, {
      type: hdr ? T.HalfFloatType : T.UnsignedByteType,
      depthBuffer: false,
    });
  const frame = target();
  frame.depthBuffer = true;
  frame.depthTexture = new T.DepthTexture(width, height);
  let previous = target(),
    next = target();
  const vp = new T.Matrix4(),
    rotation = new T.Matrix4();
  const u = {};
  for (const [key, value] of Object.entries({
    frame: frame.texture,
    depthTex: frame.depthTexture,
    history: null,
    shadowTex: null,
    inverseVP: new T.Matrix4(),
    previousVP: new T.Matrix4(),
    lightVP: new T.Matrix4(),
    pixel: new T.Vector2(1 / width, 1 / height),
    eye: camera.position,
    pond: new T.Vector3(983, world.ground(983, 975) + 0.12, -975),
    valid: 0,
    day: 1,
    seconds: 0,
    scatter: 0,
  }))
    u[key] = { value };
  const pass = new FullScreenQuad(new T.ShaderMaterial({ vertexShader, fragmentShader, uniforms: u }));
  const fxaa = new T.ShaderMaterial(FXAAShader);
  fxaa.uniforms = T.UniformsUtils.clone(FXAAShader.uniforms);
  fxaa.uniforms.resolution.value.copy(u.pixel.value);
  fxaa.fragmentShader = fxaa.fragmentShader.replace(
    /}\s*$/,
    `
    gl_FragColor.a=1.;
    #include <tonemapping_fragment>
    #include <colorspace_fragment>
  }`,
  );
  const output = new FullScreenQuad(fxaa);
  // Opposite subpixel offsets integrate thin edges without changing aim,
  // shadow fits, or the independently rendered weapon and HUD.
  let phase = 0,
    lastTime = -Infinity;
  const draw = ({ day, seconds }) => {
    const projection = camera.projectionMatrix.elements;
    const x = projection[8],
      y = projection[9];
    if (hdr) {
      projection[8] += (phase & 1 ? 0.5 : -0.5) / width;
      projection[9] += (phase & 2 ? 0.5 : -0.5) / height;
      phase = (phase + 1) % 4;
    }
    renderer.setRenderTarget(frame);
    renderer.render(scene, camera);
    draw.worldCalls = renderer.info?.render?.calls ?? 0;
    draw.worldTriangles = renderer.info?.render?.triangles ?? 0;
    vp.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse);
    u.inverseVP.value.copy(camera.projectionMatrix).invert();
    u.inverseVP.value.premultiply(rotation.copy(camera.matrixWorld).setPosition(0, 0, 0));
    projection[8] = x;
    projection[9] = y;

    u.day.value = day;
    u.seconds.value = seconds;
    const shadow = lights.at(-1).shadow;
    u.shadowTex.value = shadow.map?.texture ?? null;
    u.lightVP.value.copy(shadow.matrix);
    u.scatter.value = shadow.map ? day : 0;
    if (seconds < lastTime || seconds - lastTime > 0.2) u.valid.value = 0;
    lastTime = seconds;
    u.history.value = previous.texture;
    renderer.setRenderTarget(next);
    pass.render(renderer);
    u.previousVP.value.copy(vp);
    u.valid.value = hdr ? 1 : 0;
    fxaa.uniforms.tDiffuse.value = next.texture;
    renderer.setRenderTarget(null);
    output.render(renderer);
    [previous, next] = [next, previous];
  };
  draw.worldCalls = 0;
  draw.worldTriangles = 0;
  draw.renderTargets = [frame, previous, next];
  draw.resize = (w, h) => {
    width = w;
    height = h;
    renderer.setSize(w, h, false);
    for (const target of draw.renderTargets) target.setSize(w, h);
    u.pixel.value.set(1 / w, 1 / h);
    fxaa.uniforms.resolution.value.copy(u.pixel.value);
    u.valid.value = 0;
    phase = 0;
  };
  return draw;
}
