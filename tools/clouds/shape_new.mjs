export function density({ S, C, W, sat, mix, smooth, cover: K }, x, y, z, h) {
  if (h <= 0 || h >= 1) return 0;
  const a = C(x / 41000 + .37, .21, z / 41000), b = C(x / 15500, .63, z / 15500 + .11), cover = sat((a * .62 + b * .5 - .520) * 3.0 + K * 2.5); if (cover <= .01) return 0;
  const tall = .20 + .78 * smooth(.10, .80, cover), up = h / tall, body = smooth(0, .05, h) * sat(1.12 - up * up * .9), s = S(x / 6100, y / 5200, z / 6100), c = C(x / 6100, y / 5200, z / 6100); let d = (c * .80 + s * .30) * body; const cut = .64 - cover * .44 + .22 * (1 - smooth(0, .24, cover)); d = (d - cut) / (1 - cut);
  if (d <= 0) return 0;
  const m = C(x / 2300 + z / 5200, y / 2300, z / 2300 - x / 5200), n = W((x * .80 + z * .60) / 460, (y + x * .2) / 460, (z * .80 - x * .60) / 460);
  let e = (1 - m) * .60 + (1 - n) * .40; e = mix((1 - e) * .8, e, smooth(.02, .16, h));
  d = d - sat((e - .30) * 1.8) * .60 * (1 - sat(d * 1.25) * .72);
  if (d > 0 && d < .40) d -= (1 - W((x * .62 - z * .78) / 126 + n * .9, y / 104 + m * .8, (z * .62 + x * .78) / 126 + n * .6)) * .26 * smooth(.40, .03, d);
  d = sat(d * mix(2.2, 3.2, smooth(.03, .18, h))); return d * (.16 + .84 * d) * (.62 + .38 * n) * mix(.4, 1, smooth(0, .4, h));
}
