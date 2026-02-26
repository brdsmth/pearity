import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';
import { formatCost, formatTokens } from '../utils/format';
import { SkeletonLine } from './Skeleton';

interface StatCardProps { label: string; value: string; sub?: string; }
function StatCard({ label, value, sub }: StatCardProps) {
  return (
    <div className="bg-white dark:bg-gray-900 rounded-lg border border-gray-200 dark:border-gray-800 p-4">
      <div className="text-2xl font-bold text-gray-900 dark:text-white">{value}</div>
      <div className="text-sm text-gray-500 dark:text-gray-400 mt-0.5">{label}</div>
      {sub && <div className="text-xs text-gray-400 dark:text-gray-500 mt-1">{sub}</div>}
    </div>
  );
}

export default function DashboardStats() {
  const { data, isLoading } = useQuery({
    queryKey: ['stats'],
    queryFn: () => api.getStats(),
  });

  if (isLoading) {
    return (
      <div className="grid grid-cols-4 gap-4">
        {[...Array(4)].map((_, i) => (
          <div key={i} className="bg-white dark:bg-gray-900 rounded-lg border border-gray-200 dark:border-gray-800 p-4 space-y-2">
            <SkeletonLine className="h-8 w-16" />
            <SkeletonLine className="h-4 w-24" />
          </div>
        ))}
      </div>
    );
  }

  const s = data?.data;
  return (
    <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
      <StatCard label="Total runs" value={String(s?.total_runs ?? 0)} />
      <StatCard label="Today" value={String(s?.runs_today ?? 0)} />
      <StatCard label="Branches" value={String(s?.total_branches ?? 0)} />
      <StatCard label="Total cost" value={formatCost(s?.total_cost_usd ?? null)} sub={`${formatTokens(s?.total_tokens ?? 0)} tokens`} />
    </div>
  );
}
