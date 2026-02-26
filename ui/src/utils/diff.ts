export interface DiffOp {
  kind: 'added' | 'removed' | 'equal';
  content: string;
}

export function renderDiffOps(ops: DiffOp[]): string {
  return ops.map(op => {
    if (op.kind === 'added') return `+${op.content}`;
    if (op.kind === 'removed') return `-${op.content}`;
    return ` ${op.content}`;
  }).join('');
}
