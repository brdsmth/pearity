import { useSearchParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';
import DiffView from '../components/DiffView';
import { SkeletonLine } from '../components/Skeleton';

export default function DiffPage() {
  const [params] = useSearchParams();
  const a = params.get('a') ?? '';
  const b = params.get('b') ?? '';

  const { data, isLoading, error } = useQuery({
    queryKey: ['diff', a, b],
    queryFn: () => api.getDiff(a, b),
    enabled: !!(a && b),
  });

  if (!a || !b) {
    return (
      <div className="p-6">
        <h1 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">Diff</h1>
        <p className="text-gray-400 text-sm">
          Select two runs from the <a href="/runs" className="text-blue-500 hover:underline">Run Explorer</a> to compare them.
        </p>
      </div>
    );
  }

  if (isLoading) {
    return <div className="p-6 space-y-3"><SkeletonLine className="h-8 w-64" /><SkeletonLine className="h-64 w-full" /></div>;
  }

  if (error || !data?.data) {
    return <div className="p-6 text-red-500 text-sm">Failed to load diff: {String(error)}</div>;
  }

  return (
    <div className="p-6 space-y-4">
      <h1 className="text-xl font-semibold text-gray-900 dark:text-white">Diff</h1>
      <DiffView diff={data.data} />
    </div>
  );
}
