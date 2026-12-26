// One metre is 38 canvas units. Pointer coordinates use the inverse transform.
const scale = 38,
  origin = [54, 185];
export function aimPoint(canvas, event) {
  const box = canvas.getBoundingClientRect();
  return [
    ((event.clientX - box.left) * canvas.width) / box.width - origin[0],
    origin[1] - ((event.clientY - box.top) * canvas.height) / box.height,
  ];
}

export function street(canvas, v) {
  const g = canvas.getContext("2d");
  const [ox, oy] = origin;
  const rect = (x, y, w, h, c) => {
    g.fillStyle = c;
    g.fillRect(x, y, w, h);
  };
  const text = (label, x, y, c = "#c2d6d3") => {
    g.font = "bold 14px monospace";
    g.fillStyle = c;
    g.fillText(label, x, y);
  };
  const dot = (x, y, r, c) => {
    g.fillStyle = c;
    g.beginPath();
    g.arc(x, y, r, 0, Math.PI * 2);
    g.fill();
  };
  rect(0, 0, 860, 370, "#091719");
  rect(0, 46, 860, 278, v.rain ? "#263e48" : "#233738");
  for (let x = ox; x < 860; x += scale * 2) {
    rect(x, 46, 1, 278, "#34494b");
    rect(x, oy - 2, 29, 4, "#657162");
  }
  for (const y of [44, 324]) rect(0, y, 860, 2, "#96a99b");
  text("I1   /   CLINIC", 18, 28);
  text(v.rain ? "RAIN" : "DRY", 400, 28);
  text("HEALTH  " + v.hp, 714, 28, "#ffd783");
  const door = ox + 6 * scale;
  if (v.closed) {
    rect(door, 46, 860 - door, 278, "#101e20");
    rect(door - 4, 44, 8, 282, "#e2b873");
    text("SHUTTER CLOSED", door + 24, oy);
  } else {
    const x = ox + scale * v.car[0];
    rect(x - 50, oy - 29, 100, 58, v.marked ? "#ffd783" : "#83a39c");
    rect(x - 32, oy - 24, 62, 48, "#183136");
    rect(x - 20, oy - 24, 36, 48, "#618481");
    text("12 m  /  METAL", x - 54, oy - 48);
  }
  const [u, w] = v.aim,
    len = Math.hypot(u, w) || 1;
  g.save();
  g.translate(ox, oy);
  g.rotate(Math.atan2(-w, u));
  rect(0, -1, 800, 2, v.recovering ? "#ff8b66" : "#ffdf9f75");
  g.restore();
  dot(ox, oy, 14, "#ffd783");
  dot(ox, oy, 7, "#142725");
  for (const [[x, y], state] of v.walkers) {
    const px = ox + x * scale,
      py = oy - y * scale;
    dot(px, py, 15, "#0c1d21");
    dot(
      px,
      py,
      11,
      state === "Staggered"
        ? "#a3ccff"
        : state === "Pursuing"
          ? "#ff805d"
          : "#eac080",
    );
    text(state, px - 32, py < 90 ? py + 34 : py - 22);
  }
  text(
    v.defense
      ? !v.hp
        ? "DOWN   /   Restart defense"
        : v.remaining
          ? "HOLD THE CLINIC   /   " + v.remaining + " remaining"
          : "ROAD CLEAR   /   Restart defense"
      : "PRACTICE   /   Start defense to engage",
    18,
    352,
    "#ffd783",
  );
  text(v.reader || "NO READER", 640, 352);
}
