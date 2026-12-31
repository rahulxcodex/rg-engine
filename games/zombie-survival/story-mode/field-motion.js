import * as T from 'three';

function smooth(t, a, b) {
  const x = Math.max(0, Math.min(1, (t-a)/(b-a)));
  return x*x*(3-2*x);
}

// Sample the same simulation clock as the authored rifle clips.
export function reloadPose(reload, duration) {
  const t = 1 - (reload || 0) / (duration || 96);
  const tilt = smooth(t,0,.23) - smooth(t,.72,1);
  const reach = smooth(t,.1,.34) - smooth(t,.54,.78);
  const seat = smooth(t,.52,.64) - smooth(t,.64,.74);
  const catchBolt = smooth(t,.7,.8) - smooth(t,.8,.95);
  return { tilt, reach, seat, catchBolt };
}

export function handlingPose(fight, compact, drawStart, stowing, shoveTick) {
  const { tilt, reach, seat, catchBolt } = reloadPose(fight.reload, fight.reloadDuration);
  const swing = fight.ticks - (shoveTick ?? -30);
  const thrust = smooth(swing,2,7) - smooth(swing,7,20);
  const brace = smooth(swing,0,2) - smooth(swing,2,6);
  const age = fight.ticks - drawStart;
  const draw = stowing ? smooth(age,0,6) : 1-smooth(age,0,12);
  const settle = stowing ? 0 : smooth(age,8,12)-smooth(age,12,17);
  return {
    tilt, reach, seat, catchBolt, thrust,
    x: -.09*thrust - .042*tilt + .065*draw,
    y: (compact ? .085 : .115)*tilt + .022*seat - .42*draw + .012*settle,
    z: .04*brace - .15*thrust - .095*tilt + .09*draw + .016*catchBolt,
    pitch: .055*tilt - .065*seat - .44*draw + .024*settle,
    yaw: -.12*reach + .08*catchBolt + .28*draw,
    roll: -.28*thrust - (compact ? .94 : .62)*tilt + .12*seat - .54*draw,
  };
}

export function resonance(scene, world) {
  const ring = new T.RingGeometry(.975,1,80);
  // Recoil uses a 35-degree half-angle in the campaign ability catalog.
  const halfAngle = T.MathUtils.degToRad(35);
  const arc = new T.RingGeometry(.975,1,36,1,Math.PI/2-halfAngle,2*halfAngle);
  const waves = Array.from({length:3}, () => {
    const mesh = new T.Mesh(ring,new T.MeshBasicMaterial({
      transparent:true, blending:T.AdditiveBlending, depthWrite:false, side:T.DoubleSide,
    }));
    mesh.visible = false;
    scene.add(mesh);
    return mesh;
  });
  return (local, fight, camera) => {
    const cast = local?.cast;
    const age = cast && fight ? fight.ticks-cast.tick : -1;
    for (const [i,wave] of waves.entries()) {
      const phase = (age-i*4)/30;
      wave.visible = phase >= 0 && phase < 1 && (cast.id !== 2 || local.hush > 0);
      if (!wave.visible) continue;
      const knock = cast.id === 1, hush = cast.id === 2;
      wave.geometry = cast.id === 3 ? arc : ring;
      wave.material.color.setHex(knock ? 0xffb654 : hush ? 0x68e6ce : 0xb3acff);
      wave.material.opacity = .68 * (1-phase)**2;
      if (hush) {
        // Contract around the camera, keeping the centre of aim clear.
        wave.quaternion.copy(camera.quaternion);
        wave.position.set(0,0,-.5).applyQuaternion(camera.quaternion).add(camera.position);
        wave.scale.setScalar(.54-.39*smooth(phase,0,1));
      } else {
        const ground = knock ? world.roadHeight(cast.x,cast.z) : world.ground(cast.x,cast.z)+cast.deck;
        wave.position.set(cast.x, ground + (knock ? 1.12 : .65+i*.19), -cast.z);
        if (knock) wave.quaternion.copy(camera.quaternion);
        else wave.rotation.set(-Math.PI/2,-cast.yaw,0,'YXZ');
        wave.scale.setScalar(knock ? 1.05+phase*2.45 : .24+(cast.recoilRange-.24)*(1-(1-phase)**2));
      }
    }
    if (local?.winding && fight) return -.35*smooth(fight.ticks-local.windTick,0,6);
    if (cast?.id === 2 && !local.hush) return 0;
    return age < 0 ? 0 : (smooth(age,0,4)-smooth(age,4,19)) * (cast.id === 3 ? 1 : .52);
  };
}
