/**
 * 实体身份文本生成（与 kernel `EntityId::parse` 的严格口径一致）。
 *
 * 服务端只接受**小写连字符 UUID**（拒绝大写、花括号、`urn:` 前缀与无连字符形式），
 * 因此前端不得自行拼装其它写法；这里统一走 `crypto.randomUUID()`，缺失时按
 * RFC 4122 v4 位标记兜底生成同样形态的文本。
 */

/** 服务端 `EntityId::parse` 接受的唯一文本形态：小写连字符 UUID。 */
const CANONICAL_UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

/** 判定是否为服务端接受的规范身份文本。 */
export function isCanonicalEntityId(value: string): boolean {
  return CANONICAL_UUID.test(value);
}

/** 生成一个小写连字符 UUID 文本。 */
export function newEntityId(): string {
  const webCrypto = globalThis.crypto;
  if (webCrypto && typeof webCrypto.randomUUID === 'function') {
    return webCrypto.randomUUID().toLowerCase();
  }
  return fallbackUuid();
}

function fallbackUuid(): string {
  const bytes = new Uint8Array(16);
  const webCrypto = globalThis.crypto;
  if (webCrypto && typeof webCrypto.getRandomValues === 'function') {
    webCrypto.getRandomValues(bytes);
  } else {
    for (let index = 0; index < bytes.length; index += 1) {
      bytes[index] = Math.floor(Math.random() * 256);
    }
  }
  // RFC 4122：version 4 + variant 位。
  bytes[6] = ((bytes[6] ?? 0) & 0x0f) | 0x40;
  bytes[8] = ((bytes[8] ?? 0) & 0x3f) | 0x80;
  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  return [
    hex.slice(0, 8),
    hex.slice(8, 12),
    hex.slice(12, 16),
    hex.slice(16, 20),
    hex.slice(20, 32),
  ].join('-');
}
