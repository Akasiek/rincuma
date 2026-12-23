import { describe, expect, it } from 'vite-plus/test';
import { parseQuickAdd, type QuickAddPin } from '@/lib/quickAdd';

const projects = [
  { id: 1, name: 'Home', color: null },
  { id: 2, name: 'Home Office', color: null },
  { id: 3, name: 'Work', color: null },
];
const tags = [
  { id: 1, name: 'chore', color: null },
  { id: 2, name: 'Errand', color: null },
  { id: 3, name: 'deep work', color: null },
];
/** A Wednesday. */
const now = new Date(2026, 11, 23, 15, 30, 40);

function parse(text: string, pins: QuickAddPin[] = []) {
  const { tokens, ...result } = parseQuickAdd(text, { projects, tags, pins, now });
  const active = tokens.filter((token) => token.active).map((token) => text.slice(token.from, token.to));

  return { ...result, active };
}

function at(day: number, hour: number, minute = 0) {
  return { due_at: new Date(2026, 11, day, hour, minute).toISOString(), due_on: null };
}

describe('parseQuickAdd', () => {
  it('reads every kind of token and cleans the name', () => {
    expect(parse('Do the laundry ~Home #chore !2 12:00 tomorrow')).toEqual({
      name: 'Do the laundry',
      project_id: 1,
      tag_ids: [1],
      priority: 'high',
      due: at(24, 12),
      active: ['~Home', '#chore', '!2', '12:00 tomorrow'],
    });
  });

  it('collapses the spaces that tokens leave behind', () => {
    expect(parse('  Buy ~Home milk  #chore today ').name).toBe('Buy milk');
    expect(parse('~Home #chore').name).toBe('');
  });

  it('ignores case and adds tags up', () => {
    expect(parse('Clean ~HOME #errand #Chore #chore !URGENT')).toMatchObject({
      name: 'Clean',
      project_id: 1,
      tag_ids: [2, 1],
      priority: 'urgent',
    });
  });

  it.each(['e-mail#2', 'Wow!1', '~home,', '~Unknown', '#may', '!none', '!5', '~', '(tomorrow)', 'tomorrow,'])(
    'keeps %s as plain text',
    (text) => {
      expect(parse(text)).toEqual({ name: text, project_id: null, tag_ids: [], priority: null, due: null, active: [] });
    },
  );

  it('uses the last token of a kind and keeps the earlier ones in the name', () => {
    expect(parse('A ~Home ~Work !1 !4 tomorrow B friday')).toMatchObject({
      name: 'A ~Home !1 tomorrow B',
      project_id: 3,
      priority: 'low',
      due: { due_at: null, due_on: '2026-12-25' },
    });
  });

  it.each([
    ['tomorrow', { due_at: null, due_on: '2026-12-24' }],
    ['fri', { due_at: null, due_on: '2026-12-25' }],
    ['12:00 next monday', at(28, 12)],
    ['18:00', at(23, 18)],
    ['12:00', at(24, 12)],
    ['in 2 hours', at(23, 17, 30)],
    ['30/12', { due_at: null, due_on: '2026-12-30' }],
  ])('reads the date "%s"', (text, due) => {
    expect(parse(`Call ${text}`)).toMatchObject({ name: 'Call', due });
  });

  it('takes a name with spaces only from a pin', () => {
    const text = 'Fix lamp ~Home Office #deep work';
    const pins = [
      { from: 9, text: '~Home Office', id: 2 },
      { from: 22, text: '#deep work', id: 3 },
    ];

    expect(parse(text, pins)).toMatchObject({ name: 'Fix lamp', project_id: 2, tag_ids: [3] });
    expect(parse(text)).toMatchObject({ name: 'Fix lamp Office #deep work', project_id: 1, tag_ids: [] });
  });

  it('keeps a pin without an id as plain text', () => {
    const pins = [{ from: 5, text: 'tomorrow', id: null }];

    expect(parse('Plan tomorrow 12:00', pins)).toMatchObject({ name: 'Plan tomorrow', due: at(24, 12) });
  });

  it('drops a pin once its text changes', () => {
    expect(parse('Ask !2', [{ from: 4, text: '!1', id: null }])).toMatchObject({ name: 'Ask', priority: 'high' });
    expect(parse('Ask ~Homes', [{ from: 4, text: '~Home', id: 1 }])).toMatchObject({ name: 'Ask ~Homes' });
  });

  it('ignores a picked project that no longer exists', () => {
    expect(parse('Ask ~Gone', [{ from: 4, text: '~Gone', id: 9 }])).toMatchObject({
      name: 'Ask ~Gone',
      project_id: null,
    });
  });
});
