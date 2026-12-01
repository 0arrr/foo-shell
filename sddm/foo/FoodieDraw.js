// El motor de dibujo de los foodies, portado del artboard «Mascotas de IA — m3-pets» del canvas de
// diseño (Pets.dc.html). Dibuja en un Context2D de un Canvas de QML, en las coordenadas del diseño:
// viewBox "0 -22 100 122" (el foodie ocupa x 0…100, y −22…100; el piso está en y = 95).
//
// Si el diseño y esto no coinciden, manda el diseño (skill foodie-species). Cada especie es un caso de
// `body()`; los estados cambian ojos, boca, el objeto de adelante, lo de arriba y el movimiento.
.pragma library

var TAU = Math.PI * 2;
var WHITE = "#FFFFFF";
var FACE = "#141133";
var FACE_HI = "#1F1B4D";

// Las especies, en el orden en que llegan: el primer agente trae a Robotín.
var SPECIES = ["robot", "drop", "cat", "owl", "ghost", "bunny", "octopus", "mushroom"];

// Los 13 estados. `ORDER` es el de los chips de prueba (sin hello ni bye, que son de paso).
var STATES = ["hello", "idle", "sleeping", "thinking", "reading", "building", "running", "browsing",
    "delegating", "waiting", "done", "error", "bye"];
var ORDER = ["idle", "thinking", "reading", "building", "running", "browsing", "delegating", "waiting",
    "done", "error", "sleeping"];

// [color 1, color 2, cara, brillo de la cara, blanco, acento] por especie.
var PALETTES = {
    drop: ["#3D7BFF", "#12F2D6"],
    cat: ["#7C4DFF", "#FF4FD8"],
    owl: ["#FF6A3D", "#FFD24D"],
    ghost: ["#8E9BFF", "#E9ECFF"],
    robot: ["#00B8FF", "#6CFFB8"],
    bunny: ["#FF3D7F", "#FFB36B"],
    octopus: ["#8B5CF6", "#4FC3FF"],
    mushroom: ["#20D27A", "#D4FF5A"]
};

// Dónde van los ojos, la boca y lo de arriba en cada especie.
var ANCHORS = {
    drop: { eye_y: 60, mouth_y: 73, eye_dx: 8.5, top: 16, c: [50, 62] },
    cat: { eye_y: 59, mouth_y: 72, eye_dx: 9, top: 14, c: [50, 64] },
    owl: { eye_y: 54, mouth_y: 70, eye_dx: 9.5, top: 16, c: [50, 61], beak: true },
    ghost: { eye_y: 50, mouth_y: 63, eye_dx: 8.5, top: 24, c: [50, 54] },
    robot: { eye_y: 46, mouth_y: 59, eye_dx: 9.5, top: 10, c: [50, 48] },
    bunny: { eye_y: 63, mouth_y: 76, eye_dx: 8.5, top: 6, c: [50, 67] },
    octopus: { eye_y: 46, mouth_y: 58, eye_dx: 9, top: 20, c: [50, 48] },
    mushroom: { eye_y: 68, mouth_y: 80, eye_dx: 7.5, top: 16, c: [50, 40] }
};

function palette(species) {
    var p = PALETTES[species] || PALETTES.robot;
    return [p[0], p[1], FACE, FACE_HI, WHITE, p[1]];
}

function isSpecies(id) {
    return SPECIES.indexOf(id) >= 0;
}

function isState(id) {
    return STATES.indexOf(id) >= 0;
}

var sin = Math.sin, cos = Math.cos, abs = Math.abs, max = Math.max, min = Math.min;

function frac(x) {
    return x - Math.floor(x);
}

function rgb(h) {
    var s = h.replace("#", "");
    return [0, 2, 4].map(function (i) { return parseInt(s.slice(i, i + 2), 16) / 255; });
}

function mix(a, b, t) {
    var A = rgb(a), B = rgb(b);
    return "#" + A.map(function (v, i) {
        var x = Math.round((v + (B[i] - v) * t) * 255).toString(16).toUpperCase();
        return x.length < 2 ? "0" + x : x;
    }).join("");
}

function withAlpha(color, alpha) {
    var c = rgb(color);
    return "rgba(" + Math.round(c[0] * 255) + "," + Math.round(c[1] * 255) + "," + Math.round(c[2] * 255) + "," + alpha + ")";
}

// Un lápiz con la misma interfaz que el del diseño, sobre un Context2D.
function Pen(ctx) {
    this.ctx = ctx;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    ctx.beginPath();
}

Pen.prototype.save = function () { this.ctx.save(); };
Pen.prototype.restore = function () { this.ctx.restore(); };
Pen.prototype.translate = function (x, y) { this.ctx.translate(x, y); };
Pen.prototype.rotate = function (a) { this.ctx.rotate(a); };
Pen.prototype.scale = function (sx, sy) { this.ctx.scale(sx, sy); };
Pen.prototype.new_path = function () { this.ctx.beginPath(); };
Pen.prototype.move_to = function (x, y) { this.ctx.moveTo(x, y); };
Pen.prototype.line_to = function (x, y) { this.ctx.lineTo(x, y); };
Pen.prototype.curve_to = function (a, b, c, d, e, f) { this.ctx.bezierCurveTo(a, b, c, d, e, f); };
Pen.prototype.close = function () { this.ctx.closePath(); };
Pen.prototype.ellipse = function (cx, cy, rx, ry) {
    this.ctx.moveTo(cx + rx, cy);
    this.ctx.ellipse(cx - rx, cy - ry, 2 * rx, 2 * ry);
};
Pen.prototype.round_rect = function (x, y, w, h, r) {
    r = min(r, w / 2, h / 2);
    this.ctx.roundedRect(x, y, w, h, r, r);
};
Pen.prototype.fill = function (color, alpha) {
    var ctx = this.ctx;
    ctx.globalAlpha = alpha === undefined ? 1 : alpha;
    ctx.fillStyle = color;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.beginPath();
};
Pen.prototype.fill_grad = function (kind, geo, stops, alpha) {
    var ctx = this.ctx;
    var g = kind === "linear"
        ? ctx.createLinearGradient(geo[0], geo[1], geo[2], geo[3])
        : ctx.createRadialGradient(geo[0], geo[1], 0, geo[0], geo[1], geo[2]);
    for (var i = 0; i < stops.length; i++) g.addColorStop(stops[i][0], stops[i][1]);
    ctx.globalAlpha = alpha === undefined ? 1 : alpha;
    ctx.fillStyle = g;
    ctx.fill();
    ctx.globalAlpha = 1;
    ctx.beginPath();
};
Pen.prototype.stroke = function (color, width, alpha) {
    var ctx = this.ctx;
    ctx.globalAlpha = alpha === undefined ? 1 : alpha;
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.stroke();
    ctx.globalAlpha = 1;
    ctx.beginPath();
};
Pen.prototype.text = function (x, y, s, size, color, bold, alpha) {
    // Sin textos (las zetas de dormir): la barra y el panel de agentes del diseño dibujan solo trazos.
    if (this.noText) return;
    var ctx = this.ctx;
    ctx.globalAlpha = alpha === undefined ? 1 : alpha;
    ctx.fillStyle = color;
    ctx.font = (bold === false ? "" : "bold ") + size.toFixed(1) + "px sans-serif";
    ctx.textAlign = "center";
    ctx.fillText(s, x, y);
    ctx.globalAlpha = 1;
    ctx.beginPath();
};

// La esfera brillante de cada especie: degradé de color y la cara oscura adentro.
function orb(p, shape, pal, c, k, off, grad) {
    k = k === undefined ? 0.86 : k;
    off = off || [2.6, -3.0];
    var cx = c[0], cy = c[1];
    var g = grad || [cx - 30, cy + 30, cx + 30, cy - 30];
    shape();
    p.fill_grad("linear", g, [[0, pal[0]], [1, pal[1]]]);
    p.save();
    p.translate(cx + off[0], cy + off[1]);
    p.scale(k, k);
    p.translate(-cx, -cy);
    shape();
    p.fill_grad("radial", [cx - 6, cy - 8, 40], [[0, pal[3]], [1, pal[2]]]);
    p.restore();
}

function body(p, sp, pal, t, st) {
    var c = ANCHORS[sp].c, sx, i;
    if (sp === "drop") {
        orb(p, function () {
            p.new_path(); p.move_to(50, 14); p.curve_to(60, 30, 82, 44, 82, 64); p.curve_to(82, 83, 67, 94, 50, 94);
            p.curve_to(33, 94, 18, 83, 18, 64); p.curve_to(18, 44, 40, 30, 50, 14); p.close();
        }, pal, c);
    } else if (sp === "cat") {
        var wag = sin(t * 3) * 0.25;
        p.save(); p.translate(77, 84); p.rotate(wag); p.new_path(); p.move_to(0, 0); p.curve_to(17, -2, 17, -25, 9, -32); p.stroke(pal[1], 5); p.restore();
        [-1, 1].forEach(function (sx) {
            p.new_path(); p.move_to(50 + sx * 27, 52); p.line_to(50 + sx * 25, 16); p.line_to(50 + sx * 7, 38); p.close();
            p.fill_grad("linear", [50 + sx * 26, 52, 50 + sx * 16, 16], [[0, pal[0]], [1, pal[1]]]);
            p.new_path(); p.move_to(50 + sx * 22, 44); p.line_to(50 + sx * 22, 25); p.line_to(50 + sx * 12, 38); p.close(); p.fill(pal[2]);
        });
        orb(p, function () { p.new_path(); p.ellipse(50, 64, 30, 28); }, pal, c);
    } else if (sp === "owl") {
        var flap = ["building", "done", "waiting"].indexOf(st) >= 0 ? sin(t * 8) * 0.3 : sin(t * 1.5) * 0.06;
        [-1, 1].forEach(function (sx) {
            p.save(); p.translate(50 + sx * 28, 60); p.rotate(sx * (0.25 + flap)); p.new_path(); p.ellipse(0, 9, 6, 14);
            p.fill_grad("linear", [0, -4, 0, 24], [[0, pal[1]], [1, pal[0]]]); p.restore();
        });
        [-1, 1].forEach(function (sx) {
            p.new_path(); p.move_to(50 + sx * 25, 44); p.line_to(50 + sx * 24, 22); p.line_to(50 + sx * 10, 33); p.close();
            p.fill_grad("linear", [50 + sx * 24, 44, 50 + sx * 18, 22], [[0, pal[0]], [1, pal[1]]]);
        });
        orb(p, function () { p.new_path(); p.ellipse(50, 61, 29, 31); }, pal, c);
        p.new_path(); p.move_to(47, 61); p.line_to(53, 61); p.line_to(50, 65.5); p.close(); p.fill(pal[1]);
    } else if (sp === "ghost") {
        var ph = t * 4;
        orb(p, function () {
            p.new_path(); p.move_to(20, 80); p.line_to(20, 52); p.curve_to(20, 16, 80, 16, 80, 52); p.line_to(80, 80);
            var w = 60 / 4;
            for (var j = 0; j < 4; j++) {
                var x0 = 80 - j * w, dip = 6 + 3 * sin(ph + j * 1.6);
                p.curve_to(x0 - w * 0.25, 80 + dip, x0 - w * 0.75, 80 + dip, x0 - w, 80);
            }
            p.close();
        }, pal, c, 0.85, [2.6, -2.6]);
    } else if (sp === "robot") {
        var glow = 0.45 + 0.55 * (0.5 + 0.5 * sin(t * 5));
        p.new_path(); p.move_to(50, 20); p.line_to(50, 9); p.stroke(pal[0], 2.6);
        p.new_path(); p.ellipse(50, 7, 3.6, 3.6); p.fill(pal[1], glow);
        p.new_path(); p.round_rect(39, 76, 22, 13, 6); p.fill_grad("linear", [39, 89, 61, 76], [[0, pal[0]], [1, pal[1]]]);
        orb(p, function () { p.new_path(); p.round_rect(16, 20, 68, 56, 24); }, pal, c, 0.87, [2.4, -2.2]);
    } else if (sp === "bunny") {
        var bend = sin(t * 2) * 0.12;
        [[-1, -0.16], [1, 0.2 + bend]].forEach(function (e) {
            p.save(); p.translate(50 + e[0] * 11, 46); p.rotate(e[1]);
            orb(p, function () { p.new_path(); p.ellipse(0, -20, 7.5, 20); }, pal, [0, -20], 0.7, [1.4, -1.6], [-8, 0, 8, -40]);
            p.restore();
        });
        orb(p, function () { p.new_path(); p.ellipse(50, 68, 29, 27); }, pal, c);
    } else if (sp === "octopus") {
        for (i = 0; i < 5; i++) {
            var x0 = 31 + i * 9.5, sway = sin(t * 3 + i * 1.1) * 5;
            p.new_path(); p.move_to(x0, 60); p.curve_to(x0 + sway * 0.3, 72, x0 + sway, 80, x0 + sway * 1.4 + (i - 2) * 2, 89);
            p.stroke(mix(pal[0], pal[1], i / 4), 5.5);
        }
        orb(p, function () { p.new_path(); p.ellipse(50, 48, 30, 28); }, pal, c);
    } else if (sp === "mushroom") {
        p.new_path(); p.round_rect(34, 50, 32, 43, 15); p.fill_grad("linear", [34, 93, 66, 50], [[0, pal[0]], [1, pal[1]]]);
        p.save(); p.translate(51.2, 70.5); p.scale(0.86, 0.9); p.translate(-50, -71.5); p.new_path(); p.round_rect(34, 50, 32, 43, 15); p.fill(pal[2]); p.restore();
        orb(p, function () {
            p.new_path(); p.move_to(13, 56); p.curve_to(11, 16, 89, 16, 87, 56); p.curve_to(72, 62, 28, 62, 13, 56); p.close();
        }, pal, c, 0.86, [2.4, -2.4]);
        [[34, 41, 4], [56, 32, 3.2], [70, 45, 2.6]].forEach(function (d) { p.new_path(); p.ellipse(d[0], d[1], d[2], d[2]); p.fill(pal[1], 0.85); });
    }
}

function pill(p, x, y, w, h, ang, color, alpha) {
    p.save(); p.translate(x, y); p.rotate(ang); p.new_path(); p.round_rect(-w / 2, -h / 2, w, h, w / 2); p.fill(color, alpha); p.restore();
}

function eyes(p, a, st, t, look, seed) {
    var ex = 50, ey = a.eye_y, dx = a.eye_dx;
    var blink = frac(t / 3.7 + seed * 0.13) > 0.965;
    [-1, 1].forEach(function (sx) {
        var cx = ex + sx * dx + look[0], cy = ey + look[1];
        if (["done", "hello", "bye"].indexOf(st) >= 0) {
            p.new_path(); p.move_to(cx - 3.6, cy + 1.6); p.curve_to(cx - 2, cy - 2.6, cx + 2, cy - 2.6, cx + 3.6, cy + 1.6); p.stroke(WHITE, 2.6);
        } else if (st === "sleeping" || (blink && st !== "waiting")) {
            p.new_path(); p.move_to(cx - 3.2, cy + 0.5); p.curve_to(cx - 1.5, cy + 2.2, cx + 1.5, cy + 2.2, cx + 3.2, cy + 0.5); p.stroke(WHITE, 2.4);
        } else {
            var h = st === "waiting" ? 12 : 10.5;
            var ang = st === "error" ? -0.35 * sx : st === "thinking" ? 0.35 : 0.22;
            pill(p, cx, cy, 5.2, h, ang, WHITE);
        }
    });
}

function mouth(p, a, st, t, look) {
    var mx = 50 + look[0] * 0.6, my = a.mouth_y, w = WHITE;
    if (a.beak && ["done", "hello", "error"].indexOf(st) < 0) return;
    if (st === "done" || st === "hello") {
        p.new_path(); p.move_to(mx - 7, my - 1.5); p.curve_to(mx - 4, my + 5.5, mx + 4, my + 5.5, mx + 7, my - 1.5); p.stroke(w, 2.8);
    } else if (st === "waiting") {
        p.new_path(); p.ellipse(mx, my + 0.5, 2.6, 3); p.stroke(w, 2.2);
    } else if (st === "thinking") {
        p.new_path(); p.move_to(mx - 2, my + 0.5); p.line_to(mx + 4.5, my - 0.5); p.stroke(w, 2.4);
    } else if (st === "sleeping") {
        p.new_path(); p.ellipse(mx, my + 0.5, 1.4, 1.6); p.fill(w, 0.85);
    } else if (st === "error") {
        p.new_path(); p.move_to(mx - 5.5, my + 1);
        for (var i = 1; i < 5; i++) p.line_to(mx - 5.5 + i * 2.75, my + (i % 2 === 0 ? 1 : -1));
        p.stroke(w, 2.2);
    } else {
        var wide = st === "idle" ? 6.5 : 5;
        p.new_path(); p.move_to(mx - wide, my - 1); p.curve_to(mx - wide * 0.5, my + 3.2, mx + wide * 0.5, my + 3.2, mx + wide, my - 1); p.stroke(w, 2.6);
    }
}

// Lo que tiene adelante según el estado: terminal, casco y martillo, libro, lupa, avión de papel, gota.
function front(p, sp, st, t, a) {
    var pal = a.pal, top = a.top, hi = pal[1], i;
    if (st === "running") {
        var x = 62, y = a.eye_y + 9;
        p.new_path(); p.round_rect(x, y, 32, 21, 6); p.fill(pal[2]);
        p.new_path(); p.round_rect(x, y, 32, 21, 6); p.stroke(hi, 1.8);
        p.new_path(); p.move_to(x + 6, y + 7); p.line_to(x + 10, y + 10.5); p.line_to(x + 6, y + 14); p.stroke(WHITE, 2);
        if (frac(t * 1.6) < 0.55) { p.new_path(); p.move_to(x + 13, y + 14.5); p.line_to(x + 20, y + 14.5); p.stroke(hi, 2.2); }
    } else if (st === "building") {
        p.new_path(); p.move_to(34, top + 15); p.curve_to(34, top - 1, 66, top - 1, 66, top + 15); p.close();
        p.fill_grad("linear", [34, top + 15, 66, top], [[0, pal[0]], [1, pal[1]]]);
        p.new_path(); p.move_to(29, top + 15); p.line_to(71, top + 15); p.stroke(pal[1], 3);
        var ang = -0.3 + 0.95 * abs(sin(t * 6));
        p.save(); p.translate(80, 78); p.rotate(ang); p.new_path(); p.move_to(0, 0); p.line_to(0, -22); p.stroke(WHITE, 2.6);
        p.new_path(); p.round_rect(-6.5, -27, 13, 7, 3.5); p.fill(WHITE); p.restore();
        if (abs(sin(t * 6)) > 0.9) {
            for (i = 0; i < 3; i++) {
                var a2 = -0.6 + i * 0.6;
                p.new_path(); p.move_to(97 + cos(a2) * 2, 80 + sin(a2) * 2); p.line_to(97 + cos(a2) * 6, 80 + sin(a2) * 6); p.stroke(hi, 1.8);
            }
        }
    } else if (st === "reading") {
        var flip = frac(t / 2.4);
        [-1, 1].forEach(function (sx) {
            var page = function () {
                p.new_path(); p.move_to(50, 75); p.curve_to(50 + sx * 8, 71, 50 + sx * 15, 71, 50 + sx * 19, 73); p.line_to(50 + sx * 19, 89);
                p.curve_to(50 + sx * 15, 87, 50 + sx * 8, 87, 50, 91); p.close();
            };
            page(); p.fill(pal[2]); page(); p.stroke(WHITE, 1.8);
        });
        p.new_path(); p.move_to(50, 75); p.line_to(50, 91); p.stroke(hi, 1.6);
        if (flip < 0.25) {
            var k = flip / 0.25;
            p.new_path(); p.move_to(50, 75); p.line_to(50 + 18 * cos(k * Math.PI), 72 - 5 * sin(k * Math.PI));
            p.line_to(50 + 18 * cos(k * Math.PI), 88 - 5 * sin(k * Math.PI)); p.line_to(50, 91); p.stroke(hi, 1.4);
        }
    } else if (st === "browsing") {
        var ga = t * 2.2, gx = 68 + cos(ga) * 5, gy = a.eye_y + 6 + sin(ga) * 4;
        p.new_path(); p.move_to(gx + 5, gy + 5); p.line_to(gx + 11, gy + 11); p.stroke(WHITE, 3);
        p.new_path(); p.ellipse(gx, gy, 6.5, 6.5); p.fill(pal[2], 0.6);
        p.new_path(); p.ellipse(gx, gy, 6.5, 6.5); p.stroke(hi, 2.4);
    } else if (st === "delegating") {
        var kd = frac(t / 1.6);
        p.save(); p.translate(70 + kd * 26, 66 - kd * 34); p.rotate(-0.7);
        p.new_path(); p.move_to(-7, 0); p.line_to(7, 0); p.line_to(-5, -5); p.close(); p.move_to(-7, 0); p.line_to(7, 0); p.line_to(-3, 3.5); p.close();
        p.stroke(WHITE, 1.6, 1 - kd * 0.6); p.restore();
    } else if (st === "error") {
        var ke = frac(t / 1.4), ex = 76, ey = top + 20 + ke * 16;
        p.new_path(); p.move_to(ex, ey - 6); p.curve_to(ex + 4, ey, ex + 4, ey + 4, ex, ey + 4); p.curve_to(ex - 4, ey + 4, ex - 4, ey, ex, ey - 6); p.close();
        p.fill(hi, 1 - ke * 0.7);
    }
}

function spark(p, x, y, r, color, alpha) {
    p.new_path(); p.move_to(x, y - r); p.line_to(x, y + r); p.move_to(x - r, y); p.line_to(x + r, y); p.stroke(color, 1.8, alpha);
}

// Lo de arriba: el globo de pensar, el signo de «te necesita», las zetas y los brillos.
function overlay(p, st, t, a) {
    var pal = a.pal, top = a.top, i;
    if (st === "thinking") {
        [[66, top + 6, 2], [72, top, 3]].forEach(function (d) { p.new_path(); p.ellipse(d[0], d[1], d[2], d[2]); p.fill(pal[1]); });
        var cx = 84, cy = top - 9;
        p.new_path(); p.round_rect(cx - 13, cy - 8, 26, 16, 8); p.fill(pal[2]);
        p.new_path(); p.round_rect(cx - 13, cy - 8, 26, 16, 8); p.stroke(pal[1], 1.6);
        for (i = 0; i < 3; i++) {
            var on = 0.25 + 0.75 * max(0, sin(t * 4 - i * 0.9));
            p.new_path(); p.ellipse(cx - 6 + i * 6, cy, 1.9, 1.9); p.fill(WHITE, on);
        }
    } else if (st === "waiting") {
        var pulse = 1 + 0.08 * sin(t * 8);
        p.save(); p.translate(80, max(top, 18) - 4); p.scale(pulse, pulse);
        p.new_path(); p.ellipse(0, -1, 10, 10); p.fill(pal[1], 0.25);
        p.new_path(); p.ellipse(0, -1, 8, 8); p.fill_grad("linear", [-8, 7, 8, -9], [[0, pal[0]], [1, pal[1]]]);
        p.new_path(); p.move_to(0, -5.5); p.line_to(0, 0.5); p.stroke(pal[2], 2.6);
        p.new_path(); p.ellipse(0, 3.6, 1.4, 1.4); p.fill(pal[2]);
        p.restore();
    } else if (st === "sleeping") {
        for (i = 0; i < 3; i++) {
            var k = frac(t / 2.6 + i / 3);
            p.text(66 + k * 18 + i * 2, top + 8 - k * 26, i % 2 === 0 ? "z" : "Z", 7 + k * 6, pal[1], true, 1 - k);
        }
    } else if (st === "done" || st === "hello") {
        [[20, top + 10], [82, top + 4], [88, 60], [12, 58]].forEach(function (d, j) {
            var tw = 0.5 + 0.5 * sin(t * 6 + j * 1.7);
            spark(p, d[0], d[1], 2.5 + 2.5 * tw, j % 2 ? pal[1] : WHITE, 0.35 + 0.65 * tw);
        });
    }
}

// [dx, dy, inclinación, estiramiento] según el estado.
function motion(st, t) {
    var h;
    if (st === "idle") return [0, 0, 0, 1 + 0.025 * sin(t * 2.2)];
    if (st === "sleeping") return [0, -2, 0.05, 0.95 + 0.03 * sin(t * 1.4)];
    if (st === "thinking") return [0, 1.2 * sin(t * 2), 0.06 * sin(t * 1.3), 1];
    if (st === "building") { h = abs(sin(t * 6)); return [0, h * 2.5, 0, 1 - 0.05 * (1 - h)]; }
    if (st === "running") { h = abs(sin(t * 9)); return [0, h * 4, 0, 1 - 0.06 * (1 - h)]; }
    if (st === "waiting") { h = abs(sin(t * 5)); return [0, h * 11, 0, 1 - 0.1 * max(0, 0.3 - h) / 0.3]; }
    if (st === "done" || st === "hello") { h = abs(sin(t * 4.5)); return [0, h * 13, 0.12 * sin(t * 9) * h, 1]; }
    if (st === "error") return [2.6 * sin(t * 28) * max(0, sin(t * 1.4)), 0, 0, 1];
    if (st === "browsing") return [0, 1.5 * abs(sin(t * 2.4)), 0.04 * sin(t * 2.4), 1];
    if (st === "reading" || st === "delegating") return [0, 0.8 * sin(t * 1.8), 0, 1];
    return [0, 0, 0, 1];
}

function lookFor(st, t) {
    if (st === "thinking") return [2.2, -2.4];
    if (st === "reading") return [0, 2.2];
    if (st === "browsing") return [2 + cos(t * 2.2), 0.6 + sin(t * 2.2) * 0.8];
    if (st === "idle") {
        var k = frac(t / 7);
        return k < 0.2 ? [-2, 0] : (k > 0.5 && k < 0.65 ? [2, 0] : [0, 0]);
    }
    return [0, 0];
}

// Dibuja un foodie entero. `ctx` ya tiene que estar en coordenadas del diseño (ver `fit`).
// opts: { face: 1 o -1 (mira a la izquierda), seed: número (para que no parpadeen todos juntos),
//         shadow: bool, texts: bool (false: sin las zetas, como en la barra y el panel del diseño),
//         palette: [c1, c2] para pisar los colores }
function draw(ctx, species, state, t, opts) {
    opts = opts || {};
    var sp = ANCHORS[species] ? species : "robot";
    var st = isState(state) ? state : "thinking";
    var pal = opts.palette && opts.palette.length >= 2 ? [opts.palette[0], opts.palette[1], FACE, FACE_HI, WHITE, opts.palette[1]] : palette(sp);
    var a = {};
    for (var key in ANCHORS[sp]) a[key] = ANCHORS[sp][key];
    a.pal = pal;
    var m = motion(st, t);
    var dx = m[0], dy = m[1], tilt = m[2], stretch = m[3];
    if (sp === "ghost") dy += 3 + 2.5 * sin(t * 2);
    var look = lookFor(st, t);
    var face = opts.face || 1;
    var p = new Pen(ctx);
    p.noText = opts.texts === false;
    if (opts.shadow !== false) {
        var k = max(0.45, 1 - dy / 30);
        p.new_path(); p.ellipse(50 + dx, 95, 24 * k, 3.2 * k); p.fill(pal[0], 0.22 * k);
    }
    p.save(); p.translate(50 + dx, 94 - dy); p.rotate(tilt); p.scale(face * Math.sqrt(2 - stretch), stretch); p.translate(-50, -94);
    body(p, sp, pal, t, st);
    eyes(p, a, st, t, look, opts.seed || 0);
    mouth(p, a, st, t, look);
    front(p, sp, st, t, a);
    p.restore();
    p.save(); p.translate(dx, -dy); overlay(p, st, t, a); p.restore();
}

// Lleva el Context2D de un Canvas de w × h a las coordenadas del diseño y lo limpia. Como el <svg> del
// diseño (preserveAspectRatio por defecto, «xMidYMid meet»): la escala que entra entera, centrado. Así
// una caja de 26 × 30 (la barra) o de 40 × 46 (el panel) dibuja igual que en el artboard.
function fit(ctx, w, h) {
    ctx.reset();
    ctx.clearRect(0, 0, w, h);
    var k = Math.min(w / 100, h / 122);
    ctx.translate((w - 100 * k) / 2, (h - 122 * k) / 2);
    ctx.scale(k, k);
    ctx.translate(0, 22);
}
