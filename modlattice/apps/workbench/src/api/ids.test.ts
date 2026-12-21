import { describe, expect, it } from 'vitest';

import { isCanonicalEntityId, newEntityId } from './ids';

/** kernel `EntityId::parse` 只接受小写连字符 UUID。 */
const CANONICAL_UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/;

describe('newEntityId', () => {
  it('生成小写连字符 UUID（服务端严格口径）', () => {
    for (let index = 0; index < 20; index += 1) {
      expect(newEntityId()).toMatch(CANONICAL_UUID);
    }
  });

  it('两次生成不重复', () => {
    expect(newEntityId()).not.toBe(newEntityId());
  });
});

describe('isCanonicalEntityId', () => {
  it('只接受小写连字符 UUID（与服务端严格口径一致）', () => {
    expect(isCanonicalEntityId(newEntityId())).toBe(true);
    expect(isCanonicalEntityId('01a296ee-12ff-74b1-8629-aab50a5e3a78')).toBe(true);
    expect(isCanonicalEntityId('01A296EE-12FF-74B1-8629-AAB50A5E3A78')).toBe(false);
    expect(isCanonicalEntityId('01a296ee12ff74b18629aab50a5e3a78')).toBe(false);
    expect(isCanonicalEntityId('{01a296ee-12ff-74b1-8629-aab50a5e3a78}')).toBe(false);
    expect(isCanonicalEntityId('local-user')).toBe(false);
    expect(isCanonicalEntityId('')).toBe(false);
  });
});
