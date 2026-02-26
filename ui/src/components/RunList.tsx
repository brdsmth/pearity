import { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api, hashStr } from '../api/client';
import { formatRelativeTime, truncateHash, formatCost, formatTokens } from '../utils/format';
import RunBadges from './RunBadges';
import { SkeletonTable } from './Skeleton';

interface Props {
  limit?: number;
  branch?: string;
  tag?: string;
  showPagination?: boolean;
  showCheckboxes?: boolean;
}

export default function RunList({ limit = 50, branch, tag, showPagination = false, showCheckboxes = false }: Props) {
  const [offset, setOffset] = useState(0);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const navigate = useNavigate();

  const { data, isLoading } = useQuery({
    queryKey: ['runs', branch, tag, limit, offset],
    queryFn: () => api.listRuns({ branch: branch || undefined, tag: tag || undefined, limit, offset }),
  });

  if (isLoading) return <SkeletonTable rows={limit > 20 ? 10 : limit} />;

  const runs = data?.data ?? [];
  const total = data?.meta?.total ?? 0;

  const toggle = (id: string) => {
    setSelected(prev => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  };

  const selectedArr = [...selected];

  return (
    <div>
      {showCheckboxes && selected.size === 2 && (
        <div className="mb-2 flex items-center gap-2">
          <button
            onClick={() => navigate(`/diff?a=${selectedArr[0]}&b=${selectedArr[1]}`)}
            className="px-3 py-1.5 text-sm bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
          >
            Compare selected runs
          </button>
          <button onClick={() => setSelected(new Set())} className="text-sm text-gray-400 hover:text-gray-600">clear</button>
        </div>
      )}

      {runs.length === 0 ? (
        <div className="py-12 text-center text-gray-400 dark:text-gray-600">
          <p className="text-lg">No runs captured yet.</p>
          <p className="text-sm mt-1">Run <code className="font-mono bg-gray-100 dark:bg-gray-800 px-1 py-0.5 rounded">pearity run -- python agent.py</code> to get started.</p>
        </div>
      ) : (
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b border-gray-200 dark:border-gray-800 text-xs text-gray-500 dark:text-gray-400 uppercase tracking-wide">
              {showCheckboxes && <th className="w-8 py-2 px-3" />}
              <th className="py-2 px-3 text-left">Run ID</th>
              <th className="py-2 px-3 text-left">Branch / Tags</th>
              <th className="py-2 px-3 text-right">Steps</th>
              <th className="py-2 px-3 text-right">Tokens</th>
              <th className="py-2 px-3 text-right">Cost</th>
              <th className="py-2 px-3 text-right">Created</th>
            </tr>
          </thead>
          <tbody>
            {runs.map((run) => {
              const id = hashStr(run.id);
              const isSelected = selected.has(id);
              return (
                <tr
                  key={id}
                  className={`border-b border-gray-100 dark:border-gray-900 hover:bg-gray-50 dark:hover:bg-gray-900/50 transition-colors ${
                    isSelected ? 'bg-blue-50 dark:bg-blue-900/20' : 'even:bg-gray-50/50 dark:even:bg-gray-900/20'
                  }`}
                >
                  {showCheckboxes && (
                    <td className="py-2 px-3">
                      <input
                        type="checkbox"
                        checked={isSelected}
                        disabled={!isSelected && selected.size >= 2}
                        onChange={() => toggle(id)}
                        className="rounded"
                      />
                    </td>
                  )}
                  <td className="py-2 px-3">
                    <Link
                      to={`/runs/${id}`}
                      className="font-mono text-blue-600 dark:text-blue-400 hover:underline"
                      title={id}
                    >
                      {truncateHash(id)}
                    </Link>
                  </td>
                  <td className="py-2 px-3">
                    <RunBadges branch={run.branch} tags={run.tags} />
                  </td>
                  <td className="py-2 px-3 text-right tabular-nums text-gray-600 dark:text-gray-400">{run.step_count}</td>
                  <td className="py-2 px-3 text-right tabular-nums text-gray-600 dark:text-gray-400">{formatTokens(run.total_tokens)}</td>
                  <td className="py-2 px-3 text-right tabular-nums text-gray-600 dark:text-gray-400">{formatCost(run.cost_estimate_usd)}</td>
                  <td className="py-2 px-3 text-right tabular-nums text-gray-500 dark:text-gray-500" title={run.created_at}>
                    {formatRelativeTime(run.created_at)}
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      )}

      {showPagination && total > limit && (
        <div className="flex items-center justify-between px-3 py-2 border-t border-gray-200 dark:border-gray-800 text-sm text-gray-500">
          <span>{offset + 1}–{Math.min(offset + limit, total)} of {total}</span>
          <div className="flex gap-2">
            <button
              disabled={offset === 0}
              onClick={() => setOffset(o => Math.max(0, o - limit))}
              className="px-2 py-1 border border-gray-200 dark:border-gray-700 rounded disabled:opacity-40 hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors"
            >←</button>
            <button
              disabled={offset + limit >= total}
              onClick={() => setOffset(o => o + limit)}
              className="px-2 py-1 border border-gray-200 dark:border-gray-700 rounded disabled:opacity-40 hover:bg-gray-50 dark:hover:bg-gray-800 transition-colors"
            >→</button>
          </div>
        </div>
      )}
    </div>
  );
}
