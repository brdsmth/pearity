import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Run, api, hashStr } from '../api/client';
import { formatRelativeTime, formatCost, formatTokens, truncateHash } from '../utils/format';
import RunBadges from './RunBadges';
import Toast from './Toast';

interface Props { run: Run; }

export default function RunDetail({ run }: Props) {
  const [toast, setToast] = useState<{ msg: string; type: 'success' | 'error' } | null>(null);
  const navigate = useNavigate();
  const id = hashStr(run.id);

  const doReplay = async () => {
    try {
      const res = await api.replay(id, 'frozen');
      setToast({ msg: `Replayed → ${res.data.new_run_id.slice(0, 8)}`, type: 'success' });
    } catch (e: unknown) {
      setToast({ msg: e instanceof Error ? e.message : String(e), type: 'error' });
    }
  };

  return (
    <div className="bg-white dark:bg-gray-900 border-b border-gray-200 dark:border-gray-800 px-6 py-4">
      {toast && <Toast message={toast.msg} type={toast.type} onDismiss={() => setToast(null)} />}
      <div className="flex items-start justify-between">
        <div>
          <div className="flex items-center gap-3">
            <h1 className="font-mono text-lg font-bold text-gray-900 dark:text-white" title={id}>
              {truncateHash(id, 12)}
            </h1>
            <RunBadges branch={run.branch} tags={run.tags} />
          </div>
          <div className="mt-1 flex gap-4 text-sm text-gray-500 dark:text-gray-400">
            <span>{run.steps.length} steps</span>
            {run.timing && (
              <>
                <span>{formatTokens(run.timing.total_tokens)} tokens</span>
                <span>{formatCost(run.timing.cost_estimate_usd ?? null)}</span>
                <span>{run.timing.wall_ms}ms</span>
              </>
            )}
            <span title={run.created_at}>{formatRelativeTime(run.created_at)}</span>
          </div>
        </div>
        <div className="flex gap-2">
          <button
            onClick={() => navigate(`/diff?a=${id}`)}
            className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors"
          >Diff with…</button>
          <button
            onClick={doReplay}
            className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors"
          >Replay</button>
          <a
            href={`/evals/${id}`}
            className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors"
          >Evals</a>
        </div>
      </div>
    </div>
  );
}
