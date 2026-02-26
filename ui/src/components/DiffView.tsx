import { RunDiff } from '../api/client';

interface Props { diff: RunDiff }

function DiffRow({ label, changed, children }: { label: string; changed: boolean; children: React.ReactNode }) {
  return (
    <div className={`border-b border-gray-100 dark:border-gray-800 ${changed ? 'bg-yellow-50/50 dark:bg-yellow-900/10' : ''}`}>
      <div className="px-3 py-1 text-xs font-medium text-gray-400 uppercase tracking-wide border-b border-gray-100 dark:border-gray-800">
        {label} {changed && <span className="text-yellow-500 dark:text-yellow-400">changed</span>}
      </div>
      <div>{children}</div>
    </div>
  );
}

export default function DiffView({ diff }: Props) {
  const runA = typeof diff.run_a === 'string' ? diff.run_a : (diff.run_a as Record<string, string>)?.['0'] ?? '';
  const runB = typeof diff.run_b === 'string' ? diff.run_b : (diff.run_b as Record<string, string>)?.['0'] ?? '';

  return (
    <div className="rounded-lg border border-gray-200 dark:border-gray-800 overflow-hidden">
      {/* Header */}
      <div className="grid grid-cols-2 border-b border-gray-200 dark:border-gray-800">
        <div className="px-4 py-3 bg-red-50 dark:bg-red-900/20 border-r border-gray-200 dark:border-gray-800">
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300">Baseline: </span>
          <span className="font-mono text-xs text-red-600 dark:text-red-400">{runA.slice(0, 12)}</span>
        </div>
        <div className="px-4 py-3 bg-green-50 dark:bg-green-900/20">
          <span className="text-sm font-medium text-gray-700 dark:text-gray-300">Candidate: </span>
          <span className="font-mono text-xs text-green-600 dark:text-green-400">{runB.slice(0, 12)}</span>
        </div>
      </div>

      {/* Summary */}
      <div className="px-4 py-2 bg-gray-50 dark:bg-gray-900 text-sm text-gray-600 dark:text-gray-400 border-b border-gray-200 dark:border-gray-800">
        {diff.summary.description}
        <span className="ml-3 text-xs space-x-2">
          {diff.summary.steps_added > 0 && <span className="text-green-600 dark:text-green-400">+{diff.summary.steps_added} added</span>}
          {diff.summary.steps_removed > 0 && <span className="text-red-600 dark:text-red-400">-{diff.summary.steps_removed} removed</span>}
          {diff.summary.steps_modified > 0 && <span className="text-yellow-600 dark:text-yellow-400">~{diff.summary.steps_modified} modified</span>}
          {diff.summary.total_token_delta !== 0 && (
            <span className={diff.summary.total_token_delta > 0 ? 'text-orange-500' : 'text-green-500'}>
              {diff.summary.total_token_delta > 0 ? '+' : ''}{diff.summary.total_token_delta} tokens
            </span>
          )}
        </span>
      </div>

      {/* Diffs */}
      {diff.input_diff.changed && (
        <DiffRow label="Inputs" changed>
          <div className="grid grid-cols-2">
            <div className="px-4 py-3 border-r border-gray-100 dark:border-gray-800">
              {(diff.input_diff.ops as Array<Record<string, unknown>>).filter((op) => op['op'] === 'remove' || op['op'] === 'replace').map((op, i: number) => (
                <div key={i} className="text-xs font-mono text-red-600 dark:text-red-400 bg-red-50 dark:bg-red-900/20 rounded px-1 mb-1">
                  - {String(op['path'])}: {JSON.stringify(op['old_value'])}
                </div>
              ))}
            </div>
            <div className="px-4 py-3">
              {(diff.input_diff.ops as Array<Record<string, unknown>>).filter((op) => op['op'] === 'add' || op['op'] === 'replace').map((op, i: number) => (
                <div key={i} className="text-xs font-mono text-green-600 dark:text-green-400 bg-green-50 dark:bg-green-900/20 rounded px-1 mb-1">
                  + {String(op['path'])}: {JSON.stringify(op['value'])}
                </div>
              ))}
            </div>
          </div>
        </DiffRow>
      )}

      {diff.step_diffs.length > 0 && (
        <DiffRow label={`Steps (${diff.step_diffs.length})`} changed={diff.summary.steps_modified > 0 || diff.summary.steps_added > 0}>
          {(diff.step_diffs as Array<Record<string, unknown>>).map((sd, i: number) => (
            <div key={i} className={`flex items-center gap-2 px-4 py-2 text-sm border-b border-gray-50 dark:border-gray-900 last:border-0 ${
              sd['diff_type'] === 'added' ? 'bg-green-50/50 dark:bg-green-900/10'
              : sd['diff_type'] === 'removed' ? 'bg-red-50/50 dark:bg-red-900/10'
              : sd['diff_type'] === 'modified' ? 'bg-yellow-50/50 dark:bg-yellow-900/10'
              : ''
            }`}>
              <span className={`text-xs font-mono px-1 rounded ${
                sd['diff_type'] === 'added' ? 'bg-green-100 text-green-700 dark:bg-green-900/40 dark:text-green-300'
                : sd['diff_type'] === 'removed' ? 'bg-red-100 text-red-700 dark:bg-red-900/40 dark:text-red-300'
                : sd['diff_type'] === 'modified' ? 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/40 dark:text-yellow-300'
                : 'text-gray-400'
              }`}>{String(sd['diff_type'])}</span>
              <span className="font-mono text-xs text-gray-500">
                {String((sd['step_a'] as Record<string, string> | undefined)?.['0'] ?? (sd['step_b'] as Record<string, string> | undefined)?.['0'] ?? '').slice(0, 8)}
              </span>
            </div>
          ))}
        </DiffRow>
      )}
    </div>
  );
}
