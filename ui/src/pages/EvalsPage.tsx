import { useParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';
import EvalReport from '../components/EvalReport';
import { SkeletonLine } from '../components/Skeleton';
import { truncateHash } from '../utils/format';

export default function EvalsPage() {
  const { runId = '' } = useParams<{ runId: string }>();

  const { data, isLoading, error } = useQuery({
    queryKey: ['evals', runId],
    queryFn: () => api.getEvals(runId),
    enabled: !!runId,
  });

  if (isLoading) {
    return (
      <div className="p-6 space-y-3">
        <SkeletonLine className="h-8 w-48" />
        <SkeletonLine className="h-64 w-full" />
      </div>
    );
  }

  if (error || !data?.data) {
    return <div className="p-6 text-red-500 text-sm">Failed to load evals: {String(error)}</div>;
  }

  return (
    <div className="p-6 space-y-4">
      <div>
        <h1 className="text-xl font-semibold text-gray-900 dark:text-white">Evals</h1>
        <p className="text-sm text-gray-500 dark:text-gray-400 font-mono mt-0.5" title={runId}>
          Run {truncateHash(runId)}
        </p>
      </div>
      <EvalReport report={data.data} />
    </div>
  );
}
