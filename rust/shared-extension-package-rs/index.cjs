// Loads the wasm-bindgen (nodejs target) output built by `rust-anything build`.
const native = require('./pkg/shared_extension_package_rs.js')

// Structured values cross as JSON text. JSON has no `undefined`, NaN, -0, bigint, Date, Map, Set
// or bytes, and Rust strings no lone surrogates: those travel as one-key marker objects
// (`{"$undefined": true}`, `{"$num": "NaN"}`, `{"$map": [[k, v]]}`, `{"$bytes": [...]}`, ...),
// the same markers recordings use.
const replacer = function (k, v) {
  const raw = this[k]
  if (raw instanceof Date) return { $date: Number.isNaN(raw.getTime()) ? 'Invalid' : raw.toISOString() }
  if (typeof Buffer !== 'undefined' && Buffer.isBuffer(raw)) return { $buffer: Array.from(raw) }
  if (raw instanceof Uint8Array) return { $bytes: Array.from(raw) }
  if (raw instanceof Map) return { $map: [...raw] }
  if (raw instanceof Set) return { $set: [...raw] }
  return v === undefined ? { $undefined: true }
    : typeof v === 'bigint' ? { $bigint: String(v) }
    : typeof v === 'number' ? (Number.isFinite(v) && !Object.is(v, -0) ? v : { $num: Object.is(v, -0) ? '-0' : String(v) })
    : typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    : v
}
const encode = v => JSON.stringify(v, replacer)
const single = (v, key) => Object.keys(v).length === 1 && key in v
const revive = v => Array.isArray(v) ? v.map(revive)
  : v !== null && typeof v === 'object'
    ? (single(v, '$undefined') ? undefined
      : single(v, '$utf16') ? fromUnits(v.$utf16)
      : single(v, '$num') ? Number(v.$num)
      : single(v, '$bigint') ? BigInt(v.$bigint)
      : single(v, '$date') ? new Date(v.$date)
      : single(v, '$bytes') ? Uint8Array.from(v.$bytes)
      : single(v, '$buffer') ? Buffer.from(v.$buffer)
      : single(v, '$map') ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, '$set') ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v
// Most results carry no marker: skip the walk unless the text has one.
const decode = text => {
  const value = JSON.parse(text)
  return text.includes('"$') ? revive(value) : value
}
const fromUnits = (units) => {
  let out = ''
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192))
  return out
}

module.exports = { ...native }
const specs = {
  normalizeExtensionCategory: [[0], 'json', false],
  detectExtensionCategory: [[1], 'json', false],
  extensionCategoryLabel: [[1], 'raw', false],
  ndHostMethod: [[0], 'json', false],
  isNdHostMethod: [[1], 'raw', false],
  validateNdExtensionManifest: [[1], 'json', false],
  requiredPermissionsForManifest: [[1], 'json', false],
  manifestPermissionIssues: [[1], 'json', false],
  contributionSupportsContext: [[0, 1], 'raw', false],
  totalContributions: [[1], 'raw', false],
}
const classes = {

}
const convert = result => result === 'json' ? decode : result === 'units' ? fromUnits : x => x
// An omitted structured argument is `undefined`, not a missing value.
const prepare = (a, structured) => Array.from({ length: Math.max(a.length, structured.length) }, (_, i) => structured[i] ? encode(a[i]) : a[i])
// Functions: [structured arguments, result kind, async].
for (const [name, [structured, result, isAsync]] of Object.entries(specs)) {
  const call = native[name]
  const out = convert(result)
  module.exports[name] = isAsync
    ? async (...a) => out(await call(...prepare(a, structured)))
    : (...a) => out(call(...prepare(a, structured)))
}
// Classes: a JS class around the native one, converting arguments and results.
const INNER = Symbol('native')
for (const [name, [ctor, methods]] of Object.entries(classes)) {
  const Native = native[name]
  const Wrapped = { [name]: class { constructor(...a) { this[INNER] = new Native(...prepare(a, ctor)) } } }[name]
  for (const [method, [structured, result]] of Object.entries(methods)) {
    const out = convert(result)
    Wrapped.prototype[method] = function (...a) { return out(this[INNER][method](...prepare(a, structured))) }
  }
  module.exports[name] = Wrapped
}

// The binary wire (see rust-anything's `wire.rs`): arguments are written into `wIn` and copied into
// wasm memory in one step; results are read where the Rust side left them.
let wIn = new Uint8Array(1 << 16), iv = new DataView(wIn.buffer), at = 0, p = 0
const mem = native.rustAnythingWireMemory()
let wOut = new Uint8Array(mem.buffer), ov = new DataView(mem.buffer)
const regrow = () => {}
// Growing wasm memory replaces its buffer: views are made again when that happened.
const views = () => {
  if (wOut.buffer !== mem.buffer) {
    wOut = new Uint8Array(mem.buffer)
    ov = new DataView(mem.buffer)
  }
}
const wireCall = fn => {
  const ptr = native.rustAnythingWireIn(at)
  views()
  wOut.set(wIn.subarray(0, at), ptr)
  if (fn(at) === 0xFFFFFFFF) return false
  views()
  p = native.rustAnythingWireOut()
  return true
}

const need = n => {
  if (at + n <= wIn.length) return
  const grown = new Uint8Array(Math.max(wIn.length * 2, at + n))
  grown.set(wIn)
  wIn = grown
  iv = new DataView(wIn.buffer)
  regrow()
}
const wU8 = v => { need(1); iv.setUint8(at++, v) }
const wU32 = v => { need(4); iv.setUint32(at, v, true); at += 4 }
const wF64 = v => { need(8); iv.setFloat64(at, v, true); at += 8 }
const wUnits = s => {
  need(4 + 2 * s.length)
  iv.setUint32(at, s.length, true)
  at += 4
  for (let i = 0; i < s.length; i++) { iv.setUint16(at, s.charCodeAt(i), true); at += 2 }
}
const wStr = s => { wU8(4); wUnits(s) }
const wDyn = v => {
  switch (typeof v) {
    case 'undefined': wU8(0); return true
    case 'boolean': wU8(v ? 3 : 2); return true
    case 'number': wU8(4); wF64(v); return true
    case 'string': wU8(5); wUnits(v); return true
    case 'object':
      if (v === null) { wU8(1); return true }
      if (Array.isArray(v)) {
        wU8(6); wU32(v.length)
        for (let i = 0; i < v.length; i++) if (!wDyn(v[i])) return false
        return true
      }
      if (Object.getPrototypeOf(v) !== Object.prototype && Object.getPrototypeOf(v) !== null) return false
      {
        const keys = Object.keys(v)
        wU8(7); wU32(keys.length)
        for (const k of keys) { wUnits(k); if (!wDyn(v[k])) return false }
        return true
      }
  }
  return false
}
const rU8 = () => ov.getUint8(p++)
const rU32 = () => { const v = ov.getUint32(p, true); p += 4; return v }
const rF64 = () => { const v = ov.getFloat64(p, true); p += 8; return v }
// ignoreBOM: a leading U+FEFF is part of the string, not a byte-order mark.
const utf16 = new TextDecoder('utf-16le', { ignoreBOM: true })
const rUnits = (wellFormed) => {
  const n = rU32()
  let s
  if (n > 24 && wellFormed) s = utf16.decode(wOut.subarray(p, p + 2 * n))
  else {
    s = ''
    for (let i = 0; i < n; i++) s += String.fromCharCode(ov.getUint16(p + 2 * i, true))
  }
  p += 2 * n
  return s
}
// Tag 1: a string from Rust (well-formed); 4: raw code units, lone surrogates included.
const rStr = () => rUnits(rU8() === 1)
const rDyn = () => {
  switch (rU8()) {
    case 0: return undefined
    case 1: return null
    case 2: return false
    case 3: return true
    case 4: return rF64()
    case 5: return rUnits(false)
    case 6: { const n = rU32(); const a = new Array(n); for (let i = 0; i < n; i++) a[i] = rDyn(); return a }
    case 7: { const n = rU32(); const o = {}; for (let i = 0; i < n; i++) { const k = rUnits(false); o[k] = rDyn() } return o }
  }
}

// `normalizeExtensionCategory`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.normalizeExtensionCategory
const call = native.normalizeExtensionCategoryWire
const encode = (a0) => {
at = 0
if (a0 === undefined) {
wU8(0)
} else if (a0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a0 !== 'string') return false
wStr(a0)
}
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.normalizeExtensionCategory = function normalizeExtensionCategory (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `detectExtensionCategory`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.detectExtensionCategory
const call = native.detectExtensionCategoryWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "id": {
wU8(0)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "name": {
wU8(1)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f0 !== 'string') return false
wStr(f0)
}
break
}
case "description": {
wU8(2)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f0 !== 'string') return false
wStr(f0)
}
break
}
case "category": {
wU8(3)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f0 !== 'string') return false
wStr(f0)
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 1) return false
iv.setUint8(at0, n0)
}
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.detectExtensionCategory = function detectExtensionCategory (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `extensionCategoryLabel`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.extensionCategoryLabel
const call = native.extensionCategoryLabelWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.extensionCategoryLabel = function extensionCategoryLabel (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `ndHostMethod`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.ndHostMethod
const call = native.ndHostMethodWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
{
const g0 = rU8()
if (g0 === 0) t = undefined
else if (g0 === 2) t = null
else {
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["id"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["title"] = v1
break
}
case 2: {
let v1
v1 = rDyn()
o1["permission"] = v1
break
}
case 3: {
let v1
if (rU8() === 0) v1 = null
else {
const n2 = rU32()
const a2 = new Array(n2)
for (let i2 = 0; i2 < n2; i2++) {
let v2
v2 = rStr()
a2[i2] = v2
}
v1 = a2
}
o1["contexts"] = v1
break
}
case 4: {
let v1
v1 = rU8() === 1
o1["sensitive"] = v1
break
}
default: {
const k1 = rStr()
o1[k1] = rDyn()
}
}
}
t = o1
}
}
}
return t
}
module.exports.ndHostMethod = function ndHostMethod (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `isNdHostMethod`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isNdHostMethod
const call = native.isNdHostMethodWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.isNdHostMethod = function isNdHostMethod (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `validateNdExtensionManifest`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.validateNdExtensionManifest
const call = native.validateNdExtensionManifestWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.validateNdExtensionManifest = function validateNdExtensionManifest (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `requiredPermissionsForManifest`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.requiredPermissionsForManifest
const call = native.requiredPermissionsForManifestWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "protocol": {
wU8(0)
const f0 = a0[k0]
if (!wDyn(f0)) return false
break
}
case "id": {
wU8(1)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "name": {
wU8(2)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "description": {
wU8(3)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "version": {
wU8(4)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "apiVersion": {
wU8(5)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'number') return false
wF64(f0)
break
}
case "contexts": {
wU8(6)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (typeof v1 !== 'string') return false
wStr(v1)
}
break
}
case "permissions": {
wU8(7)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (!wDyn(v1)) return false
}
break
}
case "settings": {
wU8(8)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "key": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "type": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "default": {
wU8(3)
const f2 = v1[k2]
if (!wDyn(f2)) return false
break
}
case "description": {
wU8(4)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 3) return false
iv.setUint8(at2, n2)
}
}
break
}
case "contributions": {
wU8(9)
r0++
const f0 = a0[k0]
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "tools": {
wU8(0)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "toolName": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "skills": {
wU8(1)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "instructions": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "commands": {
wU8(2)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "keywords": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "host": {
wU8(5)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "openViewId": {
wU8(6)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "startsAgent": {
wU8(7)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "views": {
wU8(3)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "kind": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "host": {
wU8(5)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "itemTitleKey": {
wU8(6)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "itemBodyKey": {
wU8(7)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "entry": {
wU8(8)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "refreshIntervalMs": {
wU8(9)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "actions": {
wU8(10)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "workflows": {
wU8(4)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "pluginId": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 5) return false
iv.setUint8(at1, n1)
}
break
}
case "executable": {
wU8(10)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "kind": {
wU8(0)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "command": {
wU8(1)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "args": {
wU8(2)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (typeof v2 !== 'string') return false
wStr(v2)
}
break
}
case "env": {
wU8(3)
r1++
const f1 = f0[k1]
if (f1 === null || typeof f1 !== 'object' || Array.isArray(f1)) return false
{
const k2 = Object.keys(f1)
wU8(1)
wU32(k2.length)
for (const key2 of k2) {
wStr(key2)
const v2 = f1[key2]
if (typeof v2 !== 'string') return false
wStr(v2)
}
}
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 4) return false
iv.setUint8(at1, n1)
}
}
break
}
case "category": {
wU8(11)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f0 !== 'string') return false
wStr(f0)
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 9) return false
iv.setUint8(at0, n0)
}
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rDyn()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.requiredPermissionsForManifest = function requiredPermissionsForManifest (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `manifestPermissionIssues`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.manifestPermissionIssues
const call = native.manifestPermissionIssuesWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "protocol": {
wU8(0)
const f0 = a0[k0]
if (!wDyn(f0)) return false
break
}
case "id": {
wU8(1)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "name": {
wU8(2)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "description": {
wU8(3)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "version": {
wU8(4)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "apiVersion": {
wU8(5)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'number') return false
wF64(f0)
break
}
case "contexts": {
wU8(6)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (typeof v1 !== 'string') return false
wStr(v1)
}
break
}
case "permissions": {
wU8(7)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (!wDyn(v1)) return false
}
break
}
case "settings": {
wU8(8)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "key": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "type": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "default": {
wU8(3)
const f2 = v1[k2]
if (!wDyn(f2)) return false
break
}
case "description": {
wU8(4)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 3) return false
iv.setUint8(at2, n2)
}
}
break
}
case "contributions": {
wU8(9)
r0++
const f0 = a0[k0]
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "tools": {
wU8(0)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "toolName": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "skills": {
wU8(1)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "instructions": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "commands": {
wU8(2)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "keywords": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "host": {
wU8(5)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "openViewId": {
wU8(6)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "startsAgent": {
wU8(7)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "views": {
wU8(3)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "kind": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "host": {
wU8(5)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "itemTitleKey": {
wU8(6)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "itemBodyKey": {
wU8(7)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "entry": {
wU8(8)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "refreshIntervalMs": {
wU8(9)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "actions": {
wU8(10)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
case "workflows": {
wU8(4)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (v2 === null || typeof v2 !== 'object' || Array.isArray(v2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in v2) {
switch (k3) {
case "id": {
wU8(0)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "title": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "contexts": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "pluginId": {
wU8(4)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 0) return false
iv.setUint8(at3, n3)
}
}
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 5) return false
iv.setUint8(at1, n1)
}
break
}
case "executable": {
wU8(10)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "kind": {
wU8(0)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "command": {
wU8(1)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "args": {
wU8(2)
r1++
const f1 = f0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (typeof v2 !== 'string') return false
wStr(v2)
}
break
}
case "env": {
wU8(3)
r1++
const f1 = f0[k1]
if (f1 === null || typeof f1 !== 'object' || Array.isArray(f1)) return false
{
const k2 = Object.keys(f1)
wU8(1)
wU32(k2.length)
for (const key2 of k2) {
wStr(key2)
const v2 = f1[key2]
if (typeof v2 !== 'string') return false
wStr(v2)
}
}
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 4) return false
iv.setUint8(at1, n1)
}
}
break
}
case "category": {
wU8(11)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f0 !== 'string') return false
wStr(f0)
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 9) return false
iv.setUint8(at0, n0)
}
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["path"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["message"] = v1
break
}
default: {
const k1 = rStr()
o1[k1] = rDyn()
}
}
}
v0 = o1
}
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.manifestPermissionIssues = function manifestPermissionIssues (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `contributionSupportsContext`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.contributionSupportsContext
const call = native.contributionSupportsContextWire
const encode = (a0, a1) => {
at = 0
if (!Array.isArray(a0)) return false
wU8(1)
wU32(a0.length)
for (let i0 = 0; i0 < a0.length; i0++) {
const v0 = a0[i0]
if (typeof v0 !== 'string') return false
wStr(v0)
}
if (!wDyn(a1)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.contributionSupportsContext = function contributionSupportsContext (...a) {
  if (a.length <= 2 && encode(a[0], a[1]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `totalContributions`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.totalContributions
const call = native.totalContributionsWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "tools": {
wU8(0)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(2)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "contexts": {
wU8(3)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
case "toolName": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 4) return false
iv.setUint8(at2, n2)
}
}
break
}
case "skills": {
wU8(1)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(2)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "contexts": {
wU8(3)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
case "instructions": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 4) return false
iv.setUint8(at2, n2)
}
}
break
}
case "commands": {
wU8(2)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(2)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "keywords": {
wU8(3)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
}
break
}
case "contexts": {
wU8(4)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
case "host": {
wU8(5)
const f2 = v1[k2]
if (!wDyn(f2)) return false
break
}
case "openViewId": {
wU8(6)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "startsAgent": {
wU8(7)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'boolean') return false
wU8(f2 ? 1 : 0)
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 3) return false
iv.setUint8(at2, n2)
}
}
break
}
case "views": {
wU8(3)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(2)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "contexts": {
wU8(3)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
case "kind": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "host": {
wU8(5)
const f2 = v1[k2]
if (!wDyn(f2)) return false
break
}
case "itemTitleKey": {
wU8(6)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "itemBodyKey": {
wU8(7)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "entry": {
wU8(8)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "refreshIntervalMs": {
wU8(9)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'number') return false
wF64(f2)
}
break
}
case "actions": {
wU8(10)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 5) return false
iv.setUint8(at2, n2)
}
}
break
}
case "workflows": {
wU8(4)
r0++
const f0 = a0[k0]
if (!Array.isArray(f0)) return false
wU8(1)
wU32(f0.length)
for (let i1 = 0; i1 < f0.length; i1++) {
const v1 = f0[i1]
if (v1 === null || typeof v1 !== 'object' || Array.isArray(v1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in v1) {
switch (k2) {
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(2)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f2 !== 'string') return false
wStr(f2)
}
break
}
case "contexts": {
wU8(3)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (!wDyn(v3)) return false
}
break
}
case "pluginId": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 4) return false
iv.setUint8(at2, n2)
}
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 5) return false
iv.setUint8(at0, n0)
}
return true
}
const decode = () => {
let t
t = rF64()
return t
}
module.exports.totalContributions = function totalContributions (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}
const guards = {
  normalizeExtensionCategory: [false, [0]],
  detectExtensionCategory: [false, []],
  extensionCategoryLabel: [false, []],
  ndHostMethod: [false, [0]],
  isNdHostMethod: [false, []],
  validateNdExtensionManifest: [false, []],
  requiredPermissionsForManifest: [false, []],
  manifestPermissionIssues: [false, []],
  contributionSupportsContext: [false, [0]],
  totalContributions: [false, []],
  compareVersions: [false, [0, 1]],
}
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/
const jsError = e => {
  const message = typeof e?.message === 'string' ? e.message : ''
  const typed = JS_ERRORS.exec(message)
  if (typed) return new globalThis[typed[1]](typed[2])
  if (/Expected$/.test(e?.code)) return Object.assign(new TypeError(message), { code: e.code })
  if (message.startsWith('Rust panic:')) e.code = 'RUST_PANIC'
  return e
}
const illFormed = v => typeof v === 'string' ? !v.isWellFormed() : Array.isArray(v) && v.some(illFormed)
for (const [name, [isAsync, strings]] of Object.entries(guards)) {
  const f = module.exports[name]
  if (typeof f !== 'function') continue
  const check = a => {
    for (const i of strings) {
      if (illFormed(a[i])) throw new TypeError(`argument ${i + 1} of ${name} has a lone surrogate, which a Rust String cannot hold`)
    }
  }
  module.exports[name] = isAsync
    ? { [name]: async function (...a) { check(a); try { return await f(...a) } catch (e) { throw jsError(e) } } }[name]
    : { [name]: function (...a) { check(a); try { return f(...a) } catch (e) { throw jsError(e) } } }[name]
}
