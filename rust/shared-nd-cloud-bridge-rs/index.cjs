// Loads the wasm-bindgen (nodejs target) output built by `rust-anything build`.
const native = require('./pkg/shared_nd_cloud_bridge_rs.js')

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
  isValidNdCloudReadBinding: [[1], 'raw', false],
  buildNdCloudKanbanProjection: [[1, 1, 0], 'json', false],
  canNdCloudDispatchLocalCommand: [[1], 'json', false],
  buildNdCloudBoardSubmission: [[1, 1, 0], 'json', false],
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

// `isValidNdCloudReadBinding`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isValidNdCloudReadBinding
const call = native.isValidNdCloudReadBindingWire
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
module.exports.isValidNdCloudReadBinding = function isValidNdCloudReadBinding (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `buildNdCloudKanbanProjection`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.buildNdCloudKanbanProjection
const call = native.buildNdCloudKanbanProjectionWire
const encode = (a0, a1, a2) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "version": {
wU8(0)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'number') return false
wF64(f0)
break
}
case "activeCompanyId": {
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
case "activeProjectId": {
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
case "companies": {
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
case "name": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "mission": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "autonomyLevel": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "subagentMode": {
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
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 7) return false
iv.setUint8(at2, n2)
}
}
break
}
case "projects": {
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "objective": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "workspacePath": {
wU8(5)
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
case "repoUrls": {
wU8(6)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "teamIds": {
wU8(7)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "progress": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "deliveryMilestoneId": {
wU8(9)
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
case "startCommand": {
wU8(10)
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
case "testCommand": {
wU8(11)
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
case "targetPort": {
wU8(12)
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
case "targetUrl": {
wU8(13)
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
case "healthCheckPath": {
wU8(14)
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
case "createdAt": {
wU8(15)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(16)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 10) return false
iv.setUint8(at2, n2)
}
}
break
}
case "roles": {
wU8(5)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "responsibility": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "systemPrompt": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "skillIds": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "providerId": {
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
case "modelId": {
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "teams": {
wU8(6)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "purpose": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "roleIds": {
wU8(4)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "skillIds": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "agents": {
wU8(7)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "roleId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "teamId": {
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
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "skillIds": {
wU8(6)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "currentTaskId": {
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
case "lastSessionId": {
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
case "providerId": {
wU8(9)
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
case "modelId": {
wU8(10)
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
case "engineModels": {
wU8(11)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const k3 = Object.keys(f2)
wU8(1)
wU32(k3.length)
for (const key3 of k3) {
wStr(key3)
const v3 = f2[key3]
if (!wDyn(v3)) return false
}
}
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "skills": {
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
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "scope": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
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
case "companyId": {
wU8(5)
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
case "projectId": {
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
case "teamId": {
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
case "roleId": {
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
case "agentId": {
wU8(9)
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
if (r2 !== 5) return false
iv.setUint8(at2, n2)
}
}
break
}
case "workflows": {
wU8(9)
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
case "name": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "scope": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "companyId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "steps": {
wU8(5)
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
case "goals": {
wU8(10)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "progress": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "createdAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "milestones": {
wU8(11)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "goalId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "order": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "tasks": {
wU8(12)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "goalId": {
wU8(3)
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
case "milestoneId": {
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
case "queueOrder": {
wU8(5)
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
case "title": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "acceptanceCriteria": {
wU8(8)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "priority": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "dependsOn": {
wU8(11)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "assigneeKind": {
wU8(12)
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
case "assignedAgentId": {
wU8(13)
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
case "assignedMemberId": {
wU8(14)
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
case "collaboratorIds": {
wU8(15)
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
case "accountableMemberId": {
wU8(16)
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
case "reviewerKind": {
wU8(17)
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
case "reviewerAgentId": {
wU8(18)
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
case "reviewerMemberId": {
wU8(19)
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
case "handoffs": {
wU8(20)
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
if (!wDyn(v3)) return false
}
}
break
}
case "workScopes": {
wU8(21)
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
case "evidenceKind": {
wU8(22)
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
case "artifactPaths": {
wU8(23)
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
case "executionSessionId": {
wU8(24)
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
case "reviewSessionId": {
wU8(25)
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
case "resultSummary": {
wU8(26)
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
case "humanSubmission": {
wU8(27)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "id": {
wU8(0)
r3++
const f3 = f2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "memberId": {
wU8(1)
r3++
const f3 = f2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "checkpointCommit": {
wU8(2)
const f3 = f2[k3]
if (f3 === undefined) {
wU8(0)
} else if (f3 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f3 !== 'string') return false
wStr(f3)
}
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 2) return false
iv.setUint8(at3, n3)
}
}
break
}
case "reviewSummary": {
wU8(28)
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
case "integrationState": {
wU8(29)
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
case "integrationSummary": {
wU8(30)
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
case "integratedHead": {
wU8(31)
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
case "sourceScheduleId": {
wU8(32)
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
case "sourceTriggerId": {
wU8(33)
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
case "sourceActivityId": {
wU8(34)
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
case "requestedSkillIds": {
wU8(35)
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
case "blockedReason": {
wU8(36)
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
case "createdAt": {
wU8(37)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(38)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 11) return false
iv.setUint8(at2, n2)
}
}
break
}
case "memory": {
wU8(13)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "title": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "content": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "tags": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "source": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "policies": {
wU8(14)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "action": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "effect": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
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
if (r2 !== 5) return false
iv.setUint8(at2, n2)
}
}
break
}
case "activity": {
wU8(15)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "type": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "message": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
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
case "runs": {
wU8(16)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "goalId": {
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
case "kind": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "sessionId": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "engineId": {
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
case "workspaceKind": {
wU8(9)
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
case "workspaceRoot": {
wU8(10)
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
case "workspaceBranch": {
wU8(11)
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
case "baselineCommit": {
wU8(12)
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
case "checkpointCommit": {
wU8(13)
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
case "verification": {
wU8(14)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "status": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "command": {
wU8(1)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "cwd": {
wU8(2)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "checkpointCommit": {
wU8(3)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "exitCode": {
wU8(4)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "reason": {
wU8(5)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "completedAt": {
wU8(6)
const f3 = f2[k3]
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
case "runtimePermitId": {
wU8(15)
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
case "output": {
wU8(16)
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
case "error": {
wU8(17)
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
case "startedAt": {
wU8(18)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "completedAt": {
wU8(19)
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 7) return false
iv.setUint8(at2, n2)
}
}
break
}
case "members": {
wU8(17)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "displayName": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(3)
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
case "status": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "accessRole": {
wU8(5)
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
case "capabilities": {
wU8(6)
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
if (!wDyn(v3)) return false
}
}
break
}
case "projectGrants": {
wU8(7)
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
if (!wDyn(v3)) return false
}
}
break
}
case "createdAt": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "messages": {
wU8(18)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "kind": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "category": {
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
case "taskId": {
wU8(5)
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
case "replyToId": {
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
case "author": {
wU8(7)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "body": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "mentionActorIds": {
wU8(9)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "runId": {
wU8(10)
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
case "createdAt": {
wU8(11)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(12)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 9) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "decisions": {
wU8(19)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "title": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "summary": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "rationale": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdBy": {
wU8(8)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "supersedesDecisionId": {
wU8(9)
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
case "createdAt": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(11)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 10) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "approvalRequests": {
wU8(20)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "targetKind": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "targetId": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "targetRevision": {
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
case "requestedBy": {
wU8(7)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "requiredApproverKind": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "resolvedAt": {
wU8(11)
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 9) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "approvalVerdicts": {
wU8(21)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "requestId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "actor": {
wU8(2)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "verdict": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "comment": {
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
case "createdAt": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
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
}
break
}
case "coordination": {
wU8(22)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "teamId": {
wU8(3)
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
case "taskId": {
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
case "runId": {
wU8(5)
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
case "agentId": {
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
case "kind": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "summary": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 16) return false
iv.setUint8(at0, n0)
}
if (!wDyn(a1)) return false
if (typeof a2 !== 'number') return false
wF64(a2)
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
v1 = rF64()
o1["schema_version"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["source_system"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["tenant_id"] = v1
break
}
case 3: {
let v1
v1 = rStr()
o1["cloud_project_id"] = v1
break
}
case 4: {
let v1
v1 = rStr()
o1["local_project_id"] = v1
break
}
case 5: {
let v1
v1 = rF64()
o1["generated_at"] = v1
break
}
case 6: {
let v1
if (rU8() === 0) v1 = null
else {
const n2 = rU32()
const a2 = new Array(n2)
for (let i2 = 0; i2 < n2; i2++) {
let v2
{
const o3 = {}
const n3 = rU8()
for (let j3 = 0; j3 < n3; j3++) {
switch (rU8()) {
case 0: {
let v3
v3 = rStr()
o3["id"] = v3
break
}
case 1: {
let v3
v3 = rStr()
o3["title"] = v3
break
}
case 2: {
let v3
v3 = rDyn()
o3["status"] = v3
break
}
case 3: {
let v3
v3 = rDyn()
o3["priority"] = v3
break
}
case 4: {
let v3
v3 = rF64()
o3["updatedAt"] = v3
break
}
default: {
const k3 = rStr()
o3[k3] = rDyn()
}
}
}
v2 = o3
}
a2[i2] = v2
}
v1 = a2
}
o1["tasks"] = v1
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
module.exports.buildNdCloudKanbanProjection = function buildNdCloudKanbanProjection (...a) {
  if (a.length <= 3 && encode(a[0], a[1], a[2]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `canNdCloudDispatchLocalCommand`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.canNdCloudDispatchLocalCommand
const call = native.canNdCloudDispatchLocalCommandWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.canNdCloudDispatchLocalCommand = function canNdCloudDispatchLocalCommand (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `buildNdCloudBoardSubmission`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.buildNdCloudBoardSubmission
const call = native.buildNdCloudBoardSubmissionWire
const encode = (a0, a1, a2) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "version": {
wU8(0)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'number') return false
wF64(f0)
break
}
case "activeCompanyId": {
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
case "activeProjectId": {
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
case "companies": {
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
case "name": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "mission": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "autonomyLevel": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "subagentMode": {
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
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 7) return false
iv.setUint8(at2, n2)
}
}
break
}
case "projects": {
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "objective": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "workspacePath": {
wU8(5)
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
case "repoUrls": {
wU8(6)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "teamIds": {
wU8(7)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "progress": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "deliveryMilestoneId": {
wU8(9)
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
case "startCommand": {
wU8(10)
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
case "testCommand": {
wU8(11)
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
case "targetPort": {
wU8(12)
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
case "targetUrl": {
wU8(13)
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
case "healthCheckPath": {
wU8(14)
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
case "createdAt": {
wU8(15)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(16)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 10) return false
iv.setUint8(at2, n2)
}
}
break
}
case "roles": {
wU8(5)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "responsibility": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "systemPrompt": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "skillIds": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "providerId": {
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
case "modelId": {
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "teams": {
wU8(6)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "purpose": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "roleIds": {
wU8(4)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "skillIds": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "agents": {
wU8(7)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "roleId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "teamId": {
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
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "skillIds": {
wU8(6)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "currentTaskId": {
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
case "lastSessionId": {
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
case "providerId": {
wU8(9)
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
case "modelId": {
wU8(10)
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
case "engineModels": {
wU8(11)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const k3 = Object.keys(f2)
wU8(1)
wU32(k3.length)
for (const key3 of k3) {
wStr(key3)
const v3 = f2[key3]
if (!wDyn(v3)) return false
}
}
}
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
case "skills": {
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
case "id": {
wU8(0)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "scope": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "name": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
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
case "companyId": {
wU8(5)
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
case "projectId": {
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
case "teamId": {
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
case "roleId": {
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
case "agentId": {
wU8(9)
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
if (r2 !== 5) return false
iv.setUint8(at2, n2)
}
}
break
}
case "workflows": {
wU8(9)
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
case "name": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "scope": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "companyId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "steps": {
wU8(5)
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
case "goals": {
wU8(10)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "progress": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "createdAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "milestones": {
wU8(11)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "goalId": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "order": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "tasks": {
wU8(12)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "goalId": {
wU8(3)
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
case "milestoneId": {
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
case "queueOrder": {
wU8(5)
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
case "title": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "acceptanceCriteria": {
wU8(8)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "priority": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "dependsOn": {
wU8(11)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "assigneeKind": {
wU8(12)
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
case "assignedAgentId": {
wU8(13)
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
case "assignedMemberId": {
wU8(14)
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
case "collaboratorIds": {
wU8(15)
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
case "accountableMemberId": {
wU8(16)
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
case "reviewerKind": {
wU8(17)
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
case "reviewerAgentId": {
wU8(18)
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
case "reviewerMemberId": {
wU8(19)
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
case "handoffs": {
wU8(20)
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
if (!wDyn(v3)) return false
}
}
break
}
case "workScopes": {
wU8(21)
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
case "evidenceKind": {
wU8(22)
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
case "artifactPaths": {
wU8(23)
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
case "executionSessionId": {
wU8(24)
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
case "reviewSessionId": {
wU8(25)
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
case "resultSummary": {
wU8(26)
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
case "humanSubmission": {
wU8(27)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "id": {
wU8(0)
r3++
const f3 = f2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "memberId": {
wU8(1)
r3++
const f3 = f2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "checkpointCommit": {
wU8(2)
const f3 = f2[k3]
if (f3 === undefined) {
wU8(0)
} else if (f3 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f3 !== 'string') return false
wStr(f3)
}
break
}
default: return false
}
if (++n3 > 255) return false
}
if (r3 !== 2) return false
iv.setUint8(at3, n3)
}
}
break
}
case "reviewSummary": {
wU8(28)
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
case "integrationState": {
wU8(29)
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
case "integrationSummary": {
wU8(30)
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
case "integratedHead": {
wU8(31)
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
case "sourceScheduleId": {
wU8(32)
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
case "sourceTriggerId": {
wU8(33)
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
case "sourceActivityId": {
wU8(34)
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
case "requestedSkillIds": {
wU8(35)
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
case "blockedReason": {
wU8(36)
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
case "createdAt": {
wU8(37)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(38)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 11) return false
iv.setUint8(at2, n2)
}
}
break
}
case "memory": {
wU8(13)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "title": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "content": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "tags": {
wU8(5)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "source": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 8) return false
iv.setUint8(at2, n2)
}
}
break
}
case "policies": {
wU8(14)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "action": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "effect": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "description": {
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
if (r2 !== 5) return false
iv.setUint8(at2, n2)
}
}
break
}
case "activity": {
wU8(15)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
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
case "type": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "message": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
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
case "runs": {
wU8(16)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "goalId": {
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
case "kind": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "sessionId": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "engineId": {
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
case "workspaceKind": {
wU8(9)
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
case "workspaceRoot": {
wU8(10)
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
case "workspaceBranch": {
wU8(11)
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
case "baselineCommit": {
wU8(12)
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
case "checkpointCommit": {
wU8(13)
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
case "verification": {
wU8(14)
const f2 = v1[k2]
if (f2 === undefined) {
wU8(0)
} else if (f2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "status": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "command": {
wU8(1)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "cwd": {
wU8(2)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "checkpointCommit": {
wU8(3)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "exitCode": {
wU8(4)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "reason": {
wU8(5)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "completedAt": {
wU8(6)
const f3 = f2[k3]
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
case "runtimePermitId": {
wU8(15)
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
case "output": {
wU8(16)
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
case "error": {
wU8(17)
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
case "startedAt": {
wU8(18)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "completedAt": {
wU8(19)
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 7) return false
iv.setUint8(at2, n2)
}
}
break
}
case "members": {
wU8(17)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "displayName": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "title": {
wU8(3)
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
case "status": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "accessRole": {
wU8(5)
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
case "capabilities": {
wU8(6)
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
if (!wDyn(v3)) return false
}
}
break
}
case "projectGrants": {
wU8(7)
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
if (!wDyn(v3)) return false
}
}
break
}
case "createdAt": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "messages": {
wU8(18)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "kind": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "category": {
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
case "taskId": {
wU8(5)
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
case "replyToId": {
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
case "author": {
wU8(7)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "body": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "mentionActorIds": {
wU8(9)
r2++
const f2 = v1[k2]
if (!Array.isArray(f2)) return false
wU8(1)
wU32(f2.length)
for (let i3 = 0; i3 < f2.length; i3++) {
const v3 = f2[i3]
if (typeof v3 !== 'string') return false
wStr(v3)
}
break
}
case "runId": {
wU8(10)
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
case "createdAt": {
wU8(11)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(12)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 9) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "decisions": {
wU8(19)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "title": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "summary": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "rationale": {
wU8(6)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdBy": {
wU8(8)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "supersedesDecisionId": {
wU8(9)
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
case "createdAt": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "updatedAt": {
wU8(11)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 10) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "approvalRequests": {
wU8(20)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "taskId": {
wU8(3)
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
case "targetKind": {
wU8(4)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "targetId": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "targetRevision": {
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
case "requestedBy": {
wU8(7)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "requiredApproverKind": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "status": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(10)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "resolvedAt": {
wU8(11)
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
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 9) return false
iv.setUint8(at2, n2)
}
}
}
break
}
case "approvalVerdicts": {
wU8(21)
const f0 = a0[k0]
if (f0 === undefined) {
wU8(0)
} else if (f0 === null) {
return false
wU8(2)
} else {
wU8(1)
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
case "requestId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "actor": {
wU8(2)
r2++
const f2 = v1[k2]
if (f2 === null || typeof f2 !== 'object' || Array.isArray(f2)) return false
{
const at3 = at
wU8(0)
let n3 = 0, r3 = 0
for (const k3 in f2) {
switch (k3) {
case "kind": {
wU8(0)
const f3 = f2[k3]
if (!wDyn(f3)) return false
break
}
case "id": {
wU8(1)
const f3 = f2[k3]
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
break
}
case "verdict": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "comment": {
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
case "createdAt": {
wU8(5)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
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
}
break
}
case "coordination": {
wU8(22)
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
case "companyId": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "projectId": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "teamId": {
wU8(3)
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
case "taskId": {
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
case "runId": {
wU8(5)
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
case "agentId": {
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
case "kind": {
wU8(7)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "summary": {
wU8(8)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "createdAt": {
wU8(9)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
default: return false
}
if (++n2 > 255) return false
}
if (r2 !== 6) return false
iv.setUint8(at2, n2)
}
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 16) return false
iv.setUint8(at0, n0)
}
if (!wDyn(a1)) return false
if (typeof a2 !== 'number') return false
wF64(a2)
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
v1 = rF64()
o1["schema_version"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["source_system"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["tenant_id"] = v1
break
}
case 3: {
let v1
v1 = rStr()
o1["cloud_project_id"] = v1
break
}
case 4: {
let v1
v1 = rStr()
o1["local_company_id"] = v1
break
}
case 5: {
let v1
v1 = rStr()
o1["local_project_id"] = v1
break
}
case 6: {
let v1
v1 = rF64()
o1["revision"] = v1
break
}
case 7: {
let v1
if (rU8() === 0) v1 = null
else {
const n2 = rU32()
const a2 = new Array(n2)
for (let i2 = 0; i2 < n2; i2++) {
let v2
{
const o3 = {}
const n3 = rU8()
for (let j3 = 0; j3 < n3; j3++) {
switch (rU8()) {
case 0: {
let v3
v3 = rStr()
o3["id"] = v3
break
}
case 1: {
let v3
v3 = rStr()
o3["title"] = v3
break
}
case 2: {
let v3
v3 = rDyn()
o3["status"] = v3
break
}
case 3: {
let v3
v3 = rDyn()
o3["priority"] = v3
break
}
case 4: {
let v3
v3 = rF64()
o3["updated_at"] = v3
break
}
default: {
const k3 = rStr()
o3[k3] = rDyn()
}
}
}
v2 = o3
}
a2[i2] = v2
}
v1 = a2
}
o1["tasks"] = v1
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
module.exports.buildNdCloudBoardSubmission = function buildNdCloudBoardSubmission (...a) {
  if (a.length <= 3 && encode(a[0], a[1], a[2]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}
const guards = {
  isValidNdCloudReadBinding: [false, []],
  buildNdCloudKanbanProjection: [false, []],
  canNdCloudDispatchLocalCommand: [false, []],
  buildNdCloudBoardSubmission: [false, []],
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
