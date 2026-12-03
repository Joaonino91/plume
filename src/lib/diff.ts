// « Voir les changements » : diff mot à mot entre le texte d'origine et le résultat.
// Plus longue sous-séquence commune (LCS) sur des jetons (mots et espaces).
// Le résultat est une liste de morceaux, jamais du HTML.

/** Au-delà, le calcul serait trop lourd (mémoire et temps) : on affiche le résultat sans diff. */
export const MAX_DIFF_CELLS = 2_500_000;

export type SegmentKind = 'same' | 'ins' | 'del';

export interface Segment {
  kind: SegmentKind;
  text: string;
}

const TOKENS = /\s+|[^\s]+/g;

/** Découpe un texte en mots et en espaces (sauts de ligne compris). */
export function tokenize(text: string): string[] {
  return text.match(TOKENS) ?? [];
}

/**
 * Compare `before` et `after` mot à mot.
 * Les morceaux `same` et `ins`, mis bout à bout, redonnent exactement `after`.
 * Renvoie `null` si les textes sont trop longs pour être comparés.
 */
export function diffWords(before: string, after: string): Segment[] | null {
  const a = tokenize(before);
  const b = tokenize(after);
  const n = a.length;
  const m = b.length;
  if (n * m > MAX_DIFF_CELLS) return null;

  // lcs[i * w + j] : longueur de la plus longue sous-séquence commune de a[i..] et b[j..].
  const w = m + 1;
  const lcs = new Int32Array((n + 1) * w);
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      lcs[i * w + j] = a[i] === b[j] ? lcs[(i + 1) * w + j + 1] + 1 : Math.max(lcs[(i + 1) * w + j], lcs[i * w + j + 1]);
    }
  }

  // 1. Parcours de la table : des morceaux identiques et des changements (supprimé, ajouté).
  const runs: Run[] = [];
  const change = (): Change => {
    const last = runs[runs.length - 1];
    if (last && 'del' in last) return last;
    const created: Change = { del: '', ins: '' };
    runs.push(created);
    return created;
  };
  let i = 0;
  let j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && a[i] === b[j]) {
      const last = runs[runs.length - 1];
      if (last && 'same' in last) last.same += a[i];
      else runs.push({ same: a[i] });
      i++;
      j++;
    } else if (j < m && (i >= n || lcs[i * w + j + 1] >= lcs[(i + 1) * w + j])) {
      change().ins += b[j++];
    } else {
      change().del += a[i++];
    }
  }

  // 2. Un simple espace commun coincé entre deux changements les coupe en deux
  // (« ~~peux~~ Peux-tu ~~tu~~ me ») : on regroupe (« ~~peux tu~~ Peux-tu me »).
  const merged: Run[] = [];
  for (const run of runs) {
    const prev = merged[merged.length - 1];
    const beforePrev = merged[merged.length - 2];
    if ('del' in run && prev && 'same' in prev && !prev.same.trim() && beforePrev && 'del' in beforePrev) {
      beforePrev.del += prev.same + run.del;
      beforePrev.ins += prev.same + run.ins;
      merged.pop();
    } else merged.push(run);
  }

  // 3. Morceaux à afficher. Une suppression faite seulement d'espaces n'est pas montrée ; un ajout fait
  // seulement d'espaces n'est pas surligné (mais il reste dans le texte, pour que `same` + `ins` redonnent `after`).
  const segments: Segment[] = [];
  const push = (kind: SegmentKind, text: string) => {
    if (!text) return;
    const last = segments[segments.length - 1];
    if (last && last.kind === kind) last.text += text;
    else segments.push({ kind, text });
  };
  for (const run of merged) {
    if ('same' in run) {
      push('same', run.same);
      continue;
    }
    const lead = commonPrefix(leadingSpace(run.del), leadingSpace(run.ins));
    const trail = commonSuffix(trailingSpace(run.del.slice(lead.length)), trailingSpace(run.ins.slice(lead.length)));
    const del = run.del.slice(lead.length, run.del.length - trail.length);
    const ins = run.ins.slice(lead.length, run.ins.length - trail.length);
    push('same', lead);
    if (del.trim()) push('del', del);
    push(ins.trim() ? 'ins' : 'same', ins);
    push('same', trail);
  }
  return segments;
}

interface Change {
  del: string;
  ins: string;
}
type Run = { same: string } | Change;

const leadingSpace = (text: string) => /^\s*/.exec(text)![0];
const trailingSpace = (text: string) => /\s*$/.exec(text)![0];

function commonPrefix(a: string, b: string): string {
  let k = 0;
  while (k < a.length && k < b.length && a[k] === b[k]) k++;
  return a.slice(0, k);
}

function commonSuffix(a: string, b: string): string {
  let k = 0;
  while (k < a.length && k < b.length && a[a.length - 1 - k] === b[b.length - 1 - k]) k++;
  return a.slice(a.length - k);
}
