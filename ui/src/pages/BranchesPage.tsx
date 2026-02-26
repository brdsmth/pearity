import { useQuery } from '@tanstack/react-query';
import { api } from '../api/client';
import BranchList from '../components/BranchList';
import { SkeletonTable } from '../components/Skeleton';

export default function BranchesPage() {
  const branches = useQuery({ queryKey: ['branches'], queryFn: () => api.listBranches() });
  const tags = useQuery({ queryKey: ['tags'], queryFn: () => api.listTags() });
  const promotions = useQuery({ queryKey: ['promotions'], queryFn: () => api.listPromotions() });

  if (branches.isLoading || tags.isLoading) {
    return <div className="p-6"><SkeletonTable rows={5} /></div>;
  }

  return (
    <div className="p-6 space-y-8">
      <div>
        <h1 className="text-xl font-semibold text-gray-900 dark:text-white mb-4">Branches</h1>
        <BranchList items={branches.data?.data ?? []} type="branch" />
      </div>

      <div>
        <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">Tags</h2>
        <BranchList items={tags.data?.data ?? []} type="tag" />
      </div>

      <div>
        <h2 className="text-lg font-semibold text-gray-900 dark:text-white mb-4">Promotions</h2>
        <BranchList items={promotions.data?.data ?? []} type="promotion" />
      </div>
    </div>
  );
}
