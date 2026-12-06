// Loads the native module built by `rust-anything build`.
const native = require('./extensions_rs.node')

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
  extractQuotedBody: [[1], 'raw', false],
  parseHeaders: [[0], 'json', false],
  asAccountStatus: [[1], 'json', false],
  asAccountId: [[1], 'raw', false],
  redactRequestForHistory: [[1], 'json', false],
  sanitizeApiStudioRequest: [[1], 'json', false],
  capsFromSettings: [[1], 'json', false],
  parseDisplaySize: [[0], 'json', false],
  asMiniEntryId: [[1], 'raw', false],
  sortPackageViews: [[1], 'json', false],
  parseIsoDate: [[0], 'json', false],
  advanceRenewalDate: [[0, 0, 0], 'json', false],
  validateSubscriptionInput: [[1], 'json', false],
  classifyRemoteTransport: [[0, 1], 'json', false],
  starterKitFiles: [[], 'json', false],
  asTicTacToeOutcome: [[1], 'raw', false],
  asTutorLessonStatus: [[1], 'raw', false],
  asWizardChessOutcome: [[1], 'raw', false],
  translateRequest: [[1], 'json', false],
  translationUrl: [[1], 'raw', false],
  parseWebviewAssetUrl: [[0], 'json', false],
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

// The binary wire (see rust-anything's `wire.rs`): arguments are written into `wIn`, results read
// from `wOut`; both are registered with the native module once.
let wIn = new Uint8Array(1 << 16), wOut = new Uint8Array(1 << 16)
let iv = new DataView(wIn.buffer), ov = new DataView(wOut.buffer), at = 0, p = 0
native.rustAnythingWireInit(wIn, wOut)
const regrow = () => native.rustAnythingWireInit(wIn, wOut)
// Runs a wire function; a result larger than `wOut` is fetched once `wOut` has grown.
const wireCall = fn => {
  const n = fn(at)
  if (Number.isNaN(n)) return false
  if (n < 0) {
    wOut = new Uint8Array(Math.max(wOut.length * 2, -n))
    ov = new DataView(wOut.buffer)
    native.rustAnythingWireInit(wIn, wOut)
    native.rustAnythingWireFlush()
  }
  p = 0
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

// `extractQuotedBody`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.extractQuotedBody
const call = native.extractQuotedBodyWire
const encode = (a0) => {
at = 0
if (!Array.isArray(a0)) return false
wU8(1)
wU32(a0.length)
for (let i0 = 0; i0 < a0.length; i0++) {
const v0 = a0[i0]
if (v0 === null || typeof v0 !== 'object' || Array.isArray(v0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in v0) {
switch (k1) {
case "line": {
wU8(0)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "literal": {
wU8(1)
const f1 = v0[k1]
if (!wDyn(f1)) return false
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 1) return false
iv.setUint8(at1, n1)
}
}
return true
}
const decode = () => {
let t
{
const g0 = rU8()
if (g0 === 0) t = undefined
else if (g0 === 2) t = null
else {
t = rStr()
}
}
return t
}
module.exports.extractQuotedBody = function extractQuotedBody (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `parseHeaders`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseHeaders
const call = native.parseHeadersWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const o0 = {}
for (let i0 = 0; i0 < n0; i0++) {
const k0 = rStr()
let v0
v0 = rStr()
o0[k0] = v0
}
t = o0
}
return t
}
module.exports.parseHeaders = function parseHeaders (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asAccountStatus`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asAccountStatus
const call = native.asAccountStatusWire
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
module.exports.asAccountStatus = function asAccountStatus (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asAccountId`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asAccountId
const call = native.asAccountIdWire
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
module.exports.asAccountId = function asAccountId (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `redactRequestForHistory`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.redactRequestForHistory
const call = native.redactRequestForHistoryWire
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
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "method": {
wU8(2)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "url": {
wU8(3)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "pathVars": {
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
case "key": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "value": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "enabled": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'boolean') return false
wU8(f2 ? 1 : 0)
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
case "params": {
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
case "key": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "value": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "enabled": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'boolean') return false
wU8(f2 ? 1 : 0)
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
case "headers": {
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
case "key": {
wU8(1)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "value": {
wU8(2)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "enabled": {
wU8(3)
r2++
const f2 = v1[k2]
if (typeof f2 !== 'boolean') return false
wU8(f2 ? 1 : 0)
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
case "body": {
wU8(7)
r0++
const f0 = a0[k0]
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "mode": {
wU8(0)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "text": {
wU8(1)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "fields": {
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
case "key": {
wU8(1)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "value": {
wU8(2)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "enabled": {
wU8(3)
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
if (r1 !== 3) return false
iv.setUint8(at1, n1)
}
break
}
case "auth": {
wU8(8)
r0++
const f0 = a0[k0]
if (f0 === null || typeof f0 !== 'object' || Array.isArray(f0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in f0) {
switch (k1) {
case "type": {
wU8(0)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "token": {
wU8(1)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "username": {
wU8(2)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "password": {
wU8(3)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "key": {
wU8(4)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "value": {
wU8(5)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "addTo": {
wU8(6)
r1++
const f1 = f0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 7) return false
iv.setUint8(at1, n1)
}
break
}
case "specId": {
wU8(9)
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
case "operationId": {
wU8(10)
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
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rStr()
o0["id"] = v0
break
}
case 1: {
let v0
v0 = rStr()
o0["name"] = v0
break
}
case 2: {
let v0
v0 = rStr()
o0["method"] = v0
break
}
case 3: {
let v0
v0 = rStr()
o0["url"] = v0
break
}
case 4: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["pathVars"] = v0
break
}
case 5: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["params"] = v0
break
}
case 6: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["headers"] = v0
break
}
case 7: {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["mode"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["text"] = v1
break
}
case 2: {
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
v3 = rDyn()
o3["id"] = v3
break
}
case 1: {
let v3
v3 = rDyn()
o3["key"] = v3
break
}
case 2: {
let v3
v3 = rDyn()
o3["value"] = v3
break
}
case 3: {
let v3
v3 = rDyn()
o3["enabled"] = v3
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
o1["fields"] = v1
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
o0["body"] = v0
break
}
case 8: {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["type"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["token"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["username"] = v1
break
}
case 3: {
let v1
v1 = rStr()
o1["password"] = v1
break
}
case 4: {
let v1
v1 = rStr()
o1["key"] = v1
break
}
case 5: {
let v1
v1 = rStr()
o1["value"] = v1
break
}
case 6: {
let v1
v1 = rStr()
o1["addTo"] = v1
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
o0["auth"] = v0
break
}
case 9: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["specId"] = v0
break
}
case 10: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["operationId"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.redactRequestForHistory = function redactRequestForHistory (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `sanitizeApiStudioRequest`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.sanitizeApiStudioRequest
const call = native.sanitizeApiStudioRequestWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rStr()
o0["id"] = v0
break
}
case 1: {
let v0
v0 = rStr()
o0["name"] = v0
break
}
case 2: {
let v0
v0 = rStr()
o0["method"] = v0
break
}
case 3: {
let v0
v0 = rStr()
o0["url"] = v0
break
}
case 4: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["pathVars"] = v0
break
}
case 5: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["params"] = v0
break
}
case 6: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["id"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["key"] = v2
break
}
case 2: {
let v2
v2 = rStr()
o2["value"] = v2
break
}
case 3: {
let v2
v2 = rU8() === 1
o2["enabled"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
a1[i1] = v1
}
v0 = a1
}
o0["headers"] = v0
break
}
case 7: {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["mode"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["text"] = v1
break
}
case 2: {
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
v3 = rDyn()
o3["id"] = v3
break
}
case 1: {
let v3
v3 = rDyn()
o3["key"] = v3
break
}
case 2: {
let v3
v3 = rDyn()
o3["value"] = v3
break
}
case 3: {
let v3
v3 = rDyn()
o3["enabled"] = v3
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
o1["fields"] = v1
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
o0["body"] = v0
break
}
case 8: {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["type"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["token"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["username"] = v1
break
}
case 3: {
let v1
v1 = rStr()
o1["password"] = v1
break
}
case 4: {
let v1
v1 = rStr()
o1["key"] = v1
break
}
case 5: {
let v1
v1 = rStr()
o1["value"] = v1
break
}
case 6: {
let v1
v1 = rStr()
o1["addTo"] = v1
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
o0["auth"] = v0
break
}
case 9: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["specId"] = v0
break
}
case 10: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["operationId"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.sanitizeApiStudioRequest = function sanitizeApiStudioRequest (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `capsFromSettings`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.capsFromSettings
const call = native.capsFromSettingsWire
const encode = (a0) => {
at = 0
if (a0 === undefined) {
wU8(0)
} else if (a0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const k0 = Object.keys(a0)
wU8(1)
wU32(k0.length)
for (const key0 of k0) {
wStr(key0)
const v0 = a0[key0]
if (!wDyn(v0)) return false
}
}
}
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rF64()
o0["text"] = v0
break
}
case 1: {
let v0
v0 = rF64()
o0["image"] = v0
break
}
case 2: {
let v0
v0 = rF64()
o0["pinned"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.capsFromSettings = function capsFromSettings (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `parseDisplaySize`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseDisplaySize
const call = native.parseDisplaySizeWire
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
v1 = rF64()
o1["width"] = v1
break
}
case 1: {
let v1
v1 = rF64()
o1["height"] = v1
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
module.exports.parseDisplaySize = function parseDisplaySize (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asMiniEntryId`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asMiniEntryId
const call = native.asMiniEntryIdWire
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
module.exports.asMiniEntryId = function asMiniEntryId (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `sortPackageViews`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.sortPackageViews
const call = native.sortPackageViewsWire
const encode = (a0) => {
at = 0
if (!Array.isArray(a0)) return false
wU8(1)
wU32(a0.length)
for (let i0 = 0; i0 < a0.length; i0++) {
const v0 = a0[i0]
if (v0 === null || typeof v0 !== 'object' || Array.isArray(v0)) return false
{
const at1 = at
wU8(0)
let n1 = 0, r1 = 0
for (const k1 in v0) {
switch (k1) {
case "id": {
wU8(0)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "name": {
wU8(1)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "description": {
wU8(2)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "version": {
wU8(3)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "protocol": {
wU8(4)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'string') return false
wStr(f1)
break
}
case "apiVersion": {
wU8(5)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'number') return false
wF64(f1)
break
}
case "source": {
wU8(6)
r1++
const f1 = v0[k1]
if (f1 === null || typeof f1 !== 'object' || Array.isArray(f1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in f1) {
switch (k2) {
case "kind": {
wU8(0)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "location": {
wU8(1)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'string') return false
wStr(f2)
break
}
case "revision": {
wU8(2)
const f2 = f1[k2]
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
if (r2 !== 2) return false
iv.setUint8(at2, n2)
}
break
}
case "installedAt": {
wU8(7)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'number') return false
wF64(f1)
break
}
case "updatedAt": {
wU8(8)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'number') return false
wF64(f1)
break
}
case "contexts": {
wU8(9)
r1++
const f1 = v0[k1]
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
case "permissions": {
wU8(10)
r1++
const f1 = v0[k1]
if (!Array.isArray(f1)) return false
wU8(1)
wU32(f1.length)
for (let i2 = 0; i2 < f1.length; i2++) {
const v2 = f1[i2]
if (!wDyn(v2)) return false
}
break
}
case "settings": {
wU8(11)
r1++
const f1 = v0[k1]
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
case "key": {
wU8(0)
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "title": {
wU8(1)
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "type": {
wU8(2)
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "default": {
wU8(3)
const f3 = v2[k3]
if (!wDyn(f3)) return false
break
}
case "description": {
wU8(4)
const f3 = v2[k3]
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
if (r3 !== 3) return false
iv.setUint8(at3, n3)
}
}
break
}
case "contributions": {
wU8(12)
r1++
const f1 = v0[k1]
if (f1 === null || typeof f1 !== 'object' || Array.isArray(f1)) return false
{
const at2 = at
wU8(0)
let n2 = 0, r2 = 0
for (const k2 in f1) {
switch (k2) {
case "tools": {
wU8(0)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "skills": {
wU8(1)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "commands": {
wU8(2)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "views": {
wU8(3)
r2++
const f2 = f1[k2]
if (typeof f2 !== 'number') return false
wF64(f2)
break
}
case "workflows": {
wU8(4)
r2++
const f2 = f1[k2]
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
break
}
case "views": {
wU8(13)
r1++
const f1 = v0[k1]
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
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "title": {
wU8(1)
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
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
case "kind": {
wU8(3)
const f3 = v2[k3]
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
case "commands": {
wU8(14)
r1++
const f1 = v0[k1]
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
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "title": {
wU8(1)
r3++
const f3 = v2[k3]
if (typeof f3 !== 'string') return false
wStr(f3)
break
}
case "description": {
wU8(2)
const f3 = v2[k3]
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
case "hasExecutable": {
wU8(15)
r1++
const f1 = v0[k1]
if (typeof f1 !== 'boolean') return false
wU8(f1 ? 1 : 0)
break
}
case "previousVersion": {
wU8(16)
const f1 = v0[k1]
if (f1 === undefined) {
wU8(0)
} else if (f1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f1 !== 'string') return false
wStr(f1)
}
break
}
case "category": {
wU8(17)
const f1 = v0[k1]
if (f1 === undefined) {
wU8(0)
} else if (f1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof f1 !== 'string') return false
wStr(f1)
}
break
}
default: return false
}
if (++n1 > 255) return false
}
if (r1 !== 16) return false
iv.setUint8(at1, n1)
}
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
o1["id"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["name"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["description"] = v1
break
}
case 3: {
let v1
v1 = rStr()
o1["version"] = v1
break
}
case 4: {
let v1
v1 = rStr()
o1["protocol"] = v1
break
}
case 5: {
let v1
v1 = rF64()
o1["apiVersion"] = v1
break
}
case 6: {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rStr()
o2["kind"] = v2
break
}
case 1: {
let v2
v2 = rStr()
o2["location"] = v2
break
}
case 2: {
let v2
{
const g3 = rU8()
if (g3 === 0) v2 = undefined
else if (g3 === 2) v2 = null
else {
v2 = rStr()
}
}
o2["revision"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
o1["source"] = v1
break
}
case 7: {
let v1
v1 = rF64()
o1["installedAt"] = v1
break
}
case 8: {
let v1
v1 = rF64()
o1["updatedAt"] = v1
break
}
case 9: {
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
case 10: {
let v1
if (rU8() === 0) v1 = null
else {
const n2 = rU32()
const a2 = new Array(n2)
for (let i2 = 0; i2 < n2; i2++) {
let v2
v2 = rDyn()
a2[i2] = v2
}
v1 = a2
}
o1["permissions"] = v1
break
}
case 11: {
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
o3["key"] = v3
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
v3 = rStr()
o3["type"] = v3
break
}
case 3: {
let v3
v3 = rDyn()
o3["default"] = v3
break
}
case 4: {
let v3
{
const g4 = rU8()
if (g4 === 0) v3 = undefined
else if (g4 === 2) v3 = null
else {
v3 = rStr()
}
}
o3["description"] = v3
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
o1["settings"] = v1
break
}
case 12: {
let v1
{
const o2 = {}
const n2 = rU8()
for (let j2 = 0; j2 < n2; j2++) {
switch (rU8()) {
case 0: {
let v2
v2 = rF64()
o2["tools"] = v2
break
}
case 1: {
let v2
v2 = rF64()
o2["skills"] = v2
break
}
case 2: {
let v2
v2 = rF64()
o2["commands"] = v2
break
}
case 3: {
let v2
v2 = rF64()
o2["views"] = v2
break
}
case 4: {
let v2
v2 = rF64()
o2["workflows"] = v2
break
}
default: {
const k2 = rStr()
o2[k2] = rDyn()
}
}
}
v1 = o2
}
o1["contributions"] = v1
break
}
case 13: {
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
{
const g4 = rU8()
if (g4 === 0) v3 = undefined
else if (g4 === 2) v3 = null
else {
v3 = rStr()
}
}
o3["description"] = v3
break
}
case 3: {
let v3
{
const g4 = rU8()
if (g4 === 0) v3 = undefined
else if (g4 === 2) v3 = null
else {
v3 = rStr()
}
}
o3["kind"] = v3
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
o1["views"] = v1
break
}
case 14: {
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
{
const g4 = rU8()
if (g4 === 0) v3 = undefined
else if (g4 === 2) v3 = null
else {
v3 = rStr()
}
}
o3["description"] = v3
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
o1["commands"] = v1
break
}
case 15: {
let v1
v1 = rU8() === 1
o1["hasExecutable"] = v1
break
}
case 16: {
let v1
{
const g2 = rU8()
if (g2 === 0) v1 = undefined
else if (g2 === 2) v1 = null
else {
v1 = rStr()
}
}
o1["previousVersion"] = v1
break
}
case 17: {
let v1
{
const g2 = rU8()
if (g2 === 0) v1 = undefined
else if (g2 === 2) v1 = null
else {
v1 = rStr()
}
}
o1["category"] = v1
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
module.exports.sortPackageViews = function sortPackageViews (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `parseIsoDate`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseIsoDate
const call = native.parseIsoDateWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rF64()
o0["year"] = v0
break
}
case 1: {
let v0
v0 = rF64()
o0["month"] = v0
break
}
case 2: {
let v0
v0 = rF64()
o0["day"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.parseIsoDate = function parseIsoDate (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `advanceRenewalDate`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.advanceRenewalDate
const call = native.advanceRenewalDateWire
const encode = (a0, a1, a2) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
if (a2 === undefined) {
wU8(0)
} else if (a2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a2 !== 'number') return false
wF64(a2)
}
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
o1["nextRenewalDate"] = v1
break
}
case 1: {
let v1
v1 = rF64()
o1["billingDay"] = v1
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
module.exports.advanceRenewalDate = function advanceRenewalDate (...a) {
  if (a.length <= 3 && encode(a[0], a[1], a[2]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `validateSubscriptionInput`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.validateSubscriptionInput
const call = native.validateSubscriptionInputWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rStr()
o0["name"] = v0
break
}
case 1: {
let v0
v0 = rF64()
o0["amount"] = v0
break
}
case 2: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["currency"] = v0
break
}
case 3: {
let v0
v0 = rStr()
o0["nextRenewalDate"] = v0
break
}
case 4: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rF64()
}
}
o0["billingDay"] = v0
break
}
case 5: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["cycle"] = v0
break
}
case 6: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rF64()
}
}
o0["reminderDays"] = v0
break
}
case 7: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["status"] = v0
break
}
case 8: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["notes"] = v0
break
}
case 9: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["url"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.validateSubscriptionInput = function validateSubscriptionInput (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `classifyRemoteTransport`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.classifyRemoteTransport
const call = native.classifyRemoteTransportWire
const encode = (a0, a1) => {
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
if (!Array.isArray(a1)) return false
wU8(1)
wU32(a1.length)
for (let i0 = 0; i0 < a1.length; i0++) {
const v0 = a1[i0]
if (!wDyn(v0)) return false
}
return true
}
const decode = () => {
let t
t = rDyn()
return t
}
module.exports.classifyRemoteTransport = function classifyRemoteTransport (...a) {
  if (a.length <= 2 && encode(a[0], a[1]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `starterKitFiles`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.starterKitFiles
const call = native.starterKitFilesWire
const encode = () => {
at = 0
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
o1["data"] = v1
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
module.exports.starterKitFiles = function starterKitFiles (...a) {
  if (a.length <= 0 && encode() && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asTicTacToeOutcome`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asTicTacToeOutcome
const call = native.asTicTacToeOutcomeWire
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
module.exports.asTicTacToeOutcome = function asTicTacToeOutcome (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asTutorLessonStatus`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asTutorLessonStatus
const call = native.asTutorLessonStatusWire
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
module.exports.asTutorLessonStatus = function asTutorLessonStatus (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `asWizardChessOutcome`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.asWizardChessOutcome
const call = native.asWizardChessOutcomeWire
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
module.exports.asWizardChessOutcome = function asWizardChessOutcome (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `translateRequest`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.translateRequest
const call = native.translateRequestWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const k0 = Object.keys(a0)
wU8(1)
wU32(k0.length)
for (const key0 of k0) {
wStr(key0)
const v0 = a0[key0]
if (!wDyn(v0)) return false
}
}
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rStr()
o0["text"] = v0
break
}
case 1: {
let v0
v0 = rStr()
o0["sourceLanguage"] = v0
break
}
case 2: {
let v0
v0 = rStr()
o0["targetLanguage"] = v0
break
}
case 3: {
let v0
v0 = rDyn()
o0["provider"] = v0
break
}
case 4: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
v0 = rStr()
}
}
o0["model"] = v0
break
}
case 5: {
let v0
{
const g1 = rU8()
if (g1 === 0) v0 = undefined
else if (g1 === 2) v0 = null
else {
if (rU8() === 0) v0 = null
else {
const n2 = rU32()
const a2 = new Array(n2)
for (let i2 = 0; i2 < n2; i2++) {
let v2
v2 = rStr()
a2[i2] = v2
}
v0 = a2
}
}
}
o0["images"] = v0
break
}
default: {
const k0 = rStr()
o0[k0] = rDyn()
}
}
}
t = o0
}
return t
}
module.exports.translateRequest = function translateRequest (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `translationUrl`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.translationUrl
const call = native.translationUrlWire
const encode = (a0) => {
at = 0
if (a0 === null || typeof a0 !== 'object' || Array.isArray(a0)) return false
{
const at0 = at
wU8(0)
let n0 = 0, r0 = 0
for (const k0 in a0) {
switch (k0) {
case "text": {
wU8(0)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "sourceLanguage": {
wU8(1)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "targetLanguage": {
wU8(2)
r0++
const f0 = a0[k0]
if (typeof f0 !== 'string') return false
wStr(f0)
break
}
case "provider": {
wU8(3)
const f0 = a0[k0]
if (!wDyn(f0)) return false
break
}
case "model": {
wU8(4)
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
case "images": {
wU8(5)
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
if (typeof v1 !== 'string') return false
wStr(v1)
}
}
break
}
default: return false
}
if (++n0 > 255) return false
}
if (r0 !== 3) return false
iv.setUint8(at0, n0)
}
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.translationUrl = function translationUrl (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}

// `parseWebviewAssetUrl`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseWebviewAssetUrl
const call = native.parseWebviewAssetUrlWire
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
o1["token"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["packageId"] = v1
break
}
case 2: {
let v1
v1 = rStr()
o1["packagePath"] = v1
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
module.exports.parseWebviewAssetUrl = function parseWebviewAssetUrl (...a) {
  if (a.length <= 1 && encode(a[0]) && wireCall(call)) {
    return decode()
  }
  return json(...a)
}
}
const guards = {
  extractQuotedBody: [false, []],
  mimeToText: [false, [0]],
  parseHeaders: [false, [0]],
  decodeHeader: [false, [0]],
  htmlToText: [false, [0]],
  normalizeTotpSecret: [false, [0]],
  asAccountStatus: [false, []],
  asAccountId: [false, []],
  redactRequestForHistory: [false, []],
  sanitizeApiStudioRequest: [false, []],
  capsFromSettings: [false, []],
  parseDisplaySize: [false, [0]],
  browserTabUrl: [false, [0]],
  miniTabTitle: [false, [0, 1]],
  asMiniEntryId: [false, []],
  sortPackageViews: [false, []],
  isLeapYear: [false, []],
  daysInMonth: [false, []],
  parseIsoDate: [false, [0]],
  formatIsoDate: [false, []],
  differenceInDays: [false, [0, 1]],
  advanceRenewalDate: [false, [0, 1]],
  validateSubscriptionInput: [false, []],
  isVirtualAdapterName: [false, [0]],
  isVirtualMac: [false, [0]],
  isUsableLocalIpv4: [false, [0]],
  classifyTransportKind: [false, [0, 1]],
  buildConnectionUrl: [false, [0, 2]],
  normalizeRemoteIp: [false, [0]],
  isAllowedLocalRemoteIp: [false, [0]],
  classifyRemoteTransport: [false, [0]],
  starterKitFiles: [false, []],
  asTicTacToeOutcome: [false, []],
  asTutorLessonStatus: [false, []],
  asWizardChessOutcome: [false, []],
  translateRequest: [false, []],
  translationUrl: [false, []],
  parseWebviewAssetUrl: [false, [0]],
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
