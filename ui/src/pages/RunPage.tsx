import { useState } from 'react';
import { useParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api, Step } from '../api/client';
import RunDetail from '../components/RunDetail';
import StepTree from '../components/StepTree';
import StepDetail from '../components/StepDetail';
import { SkeletonLine } from '../components/Skeleton';

export default function RunPage() {
  const { id } = useParams<{ id: string }>();
  const [selectedStep, setSelectedStep] = useState<Step | null>(null);

  const { data: runData, isLoading: runLoading } = useQuery({
    queryKey: ['run', id],
    queryFn: () => api.getRun(id!),
    enabled: !!id,
  });

  const { data: stepsData, isLoading: stepsLoading } = useQuery({
    queryKey: ['steps', id],
    queryFn: () => api.getSteps(id!),
    enabled: !!id,
  });

  if (runLoading) {
    return (
      <div className="p-6 space-y-4">
        <SkeletonLine className="h-8 w-64" />
        <SkeletonLine className="h-4 w-48" />
      </div>
    );
  }

  const run = runData?.data;
  const steps = stepsData?.data ?? [];

  if (!run) return <div className="p-6 text-gray-400">Run not found.</div>;

  return (
    <div className="h-full flex flex-col">
      <RunDetail run={run} />
      <div className="flex-1 flex overflow-hidden">
        <div className="flex-1 p-4 overflow-auto">
          <h2 className="text-sm font-medium text-gray-500 dark:text-gray-400 uppercase tracking-wide mb-2">Step Tree</h2>
          {stepsLoading ? (
            <div className="space-y-1">{[...Array(5)].map((_, i) => <SkeletonLine key={i} className="h-6 w-full" />)}</div>
          ) : (
            <StepTree steps={steps} onSelectStep={setSelectedStep} selectedStepId={selectedStep?.id} />
          )}
        </div>
        <div className="w-96 border-l border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-900">
          <StepDetail step={selectedStep} />
        </div>
      </div>
    </div>
  );
}
