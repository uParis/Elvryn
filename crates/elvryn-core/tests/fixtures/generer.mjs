// Fabrique les fichiers de test avec le code de la version web.
// serial(), load(), mk(), zIdx() et le déplacement sont recopiés tels quels de Paint (portfolio) ;
// seuls le DOM, les sons et l'historique sont retirés.
//
//   node crates/elvryn-core/tests/fixtures/generer.mjs
//
// croquis.dessin             un croquis tracé comme dans le navigateur
// desordre.json              un fichier abîmé : types inconnus, couleurs et épaisseurs invalides
// desordre.attendu.dessin    ce que la version web en garde après load() puis serial()
import { writeFileSync } from 'node:fs'

const here = (name) => new URL(name, import.meta.url)

// ── code de la version web ──
const paintPrefs = { smooth: true, grid: true, bg: '#202124' }
let objs = [], cam = { x: 0, y: 0, z: 1 }, nextId = 1, sel = new Set()
const S2W = (x, y) => [x / cam.z + cam.x, y / cam.z + cam.y]
const zIdx = () => (objs.length ? objs[objs.length - 1].z + 1 : 1)
const mk = (o) => ({ id: nextId++, z: zIdx(), ...o })
const apply = (op, back) => {
    if (op.k === 'add') { if (back) objs = objs.filter((o) => !op.o.includes(o)); else objs.push(...op.o) }
    if (op.k === 'del') { if (back) { objs.push(...op.o); objs.sort((a, b) => a.z - b.z) } else objs = objs.filter((o) => !op.o.includes(o)) }
    if (op.k === 'move') op.o.forEach((o) => { const dx = back ? -op.dx : op.dx, dy = back ? -op.dy : op.dy; if (o.t === 'img') { o.x += dx; o.y += dy } else for (let i = 0; i < o.p.length; i += 2) { o.p[i] += dx; o.p[i + 1] += dy } o._bb = null })
    sel = new Set([...sel].filter((id) => objs.some((o) => o.id === id)))
}
const serial = () => ({ v: 1, bg: paintPrefs.bg, cam: { x: Math.round(cam.x), y: Math.round(cam.y), z: +cam.z.toFixed(3) }, o: objs.filter((o) => o.t !== 'img').map((o) => ({ t: o.t, c: o.c, s: o.s, sm: o.sm ? 1 : undefined, p: o.p })) })
function load(data) {
    objs = []; sel = new Set()
    ;(data.o || []).forEach((o) => { if (['b', 'l', 'r', 'e'].includes(o.t) && Array.isArray(o.p)) objs.push(mk({ t: o.t, c: /^#[0-9a-f]{6}$/i.test(o.c) ? o.c : '#f4f4f5', s: Math.min(64, Math.max(1, +o.s || 4)), sm: !!o.sm, p: o.p.map(Number).filter(isFinite) })) })
    if (data.cam) cam = { x: +data.cam.x || 0, y: +data.cam.y || 0, z: Math.min(16, Math.max(.08, +data.cam.z || 1)) }
}

// ── gestes, comme les gestionnaires de pointeur de la version web ──
function brush(screen, c, s, sm) {
    const [wx, wy] = S2W(...screen[0])
    const o = mk({ t: 'b', c, s, sm, p: [wx, wy] })
    for (const sp of screen.slice(1)) {
        const [x, y] = S2W(...sp), n = o.p.length
        if (Math.hypot(x - o.p[n - 2], y - o.p[n - 1]) * cam.z > 1.6) o.p.push(+x.toFixed(1), +y.toFixed(1))
    }
    o.p = o.p.map((v) => +v.toFixed(1))
    objs.push(o)
    return o
}
function shape(t, a, b, c, s, shift) {
    const [wx, wy] = S2W(...a)
    const o = mk({ t, c, s, p: [wx, wy, wx, wy] })
    const [x, y] = S2W(...b)
    let x2 = x, y2 = y
    if (shift && o.t !== 'l') { const d = Math.max(Math.abs(x - o.p[0]), Math.abs(y - o.p[1])); x2 = o.p[0] + Math.sign(x - o.p[0]) * d; y2 = o.p[1] + Math.sign(y - o.p[1]) * d }
    o.p[2] = x2; o.p[3] = y2
    o.p = o.p.map((v) => +v.toFixed(1))
    objs.push(o)
    return o
}
function drag(list, from, steps) {
    const [sx, sy] = S2W(...from)
    let cdx = 0, cdy = 0
    for (const sp of steps) {
        const [wx, wy] = S2W(...sp)
        const dx = wx - sx - cdx, dy = wy - sy - cdy
        apply({ k: 'move', o: list, dx, dy }); cdx += dx; cdy += dy
    }
}

// ── un croquis ──
cam = { x: -137.37, y: 52.5, z: 1.3456 }
const wave = []
for (let x = 40; x <= 420; x += 3) wave.push([x, 160 + 45 * Math.sin(x / 37)])
brush(wave, '#f4f4f5', 4, true)
const zig = []
for (let k = 0; k <= 40; k++) zig.push([60 + k * 9, 300 + (k % 10 < 5 ? k % 5 : 5 - (k % 5)) * 14])
brush(zig, '#e5484d', 9, false)
brush([[500, 90]], '#f5a623', 12, true)
const loop = []
for (let t = 0; t <= 12; t += 0.09) loop.push([520 + 11 * t + 28 * Math.cos(t * 1.4), 380 - 31 * Math.sin(t * 1.4)])
const moved = brush(loop, '#3b82f6', 3, true)
shape('r', [600, 60], [820, 210], '#12b76a', 6, false)
shape('e', [610, 240], [700, 420], '#a855f7', 2, true)
shape('l', [-30, -40], [250, 30.7], '#8a5a32', 48, false)
shape('r', [860, 300], [860, 360], '#7c818b', 1, true)
// un déplacement laisse des nombres non arrondis, comme 13.700000000000001
drag([moved, objs[0]], [530, 380], [[541.3, 383.9], [559.7, 402.2], [571.1, 411.6]])
cam = { x: -12.5, y: 7.49, z: 0.83456 }
const sketch = JSON.stringify(serial())
writeFileSync(here('croquis.dessin'), sketch)

// la version web relit son propre fichier à l'identique
load(JSON.parse(sketch))
if (JSON.stringify(serial()) !== sketch) throw new Error('la version web ne relit pas son fichier à l’identique')

// ── un fichier abîmé ──
const messy = `{"v":1,"bg":"#ffffff","cam":{"x":"12.5","y":null,"z":40},"o":[
 {"t":"b","c":"#F5A623","s":"7","sm":"oui","p":[1,"2.5",null,true,"x",4,5]},
 {"t":"x","c":"#e5484d","s":4,"p":[0,0,1,1]},
 {"t":"r","c":"rouge","s":0,"p":[10,10,50,40]},
 {"t":"e","c":"#3b82f6","s":200,"p":[0,0,30,30],"sm":0},
 {"t":"l","c":"#12b76a","s":-3,"sm":[],"p":[5,5,"1e2",-7.25]},
 {"t":"b","c":"#a855f7","s":2.5,"p":"pas un tableau"},
 "texte",
 42,
 {"t":["b"],"c":"#a855f7","s":2,"p":[0,0]},
 {"t":"b","s":" 9 ","sm":"","p":[" 3 ","",[],[8],"0x10","Infinity","-1.5e1","-0",1e-7,123456789012345680000]}
]}`
writeFileSync(here('desordre.json'), messy)
paintPrefs.bg = '#f6f1e4'
load(JSON.parse(messy))
writeFileSync(here('desordre.attendu.dessin'), JSON.stringify(serial()))
console.log('ok')
