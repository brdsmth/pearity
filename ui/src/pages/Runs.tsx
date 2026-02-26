import { useState } from 'react';
import RunList from '../components/RunList';
import SearchBar from '../components/SearchBar';

export default function Runs() {
  const [branch, setBranch] = useState('');
  const [tag, setTag] = useState('');

  return (
    <div className="p-6 space-y-4">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-gray-900 dark:text-white">Runs</h1>
        <SearchBar branch={branch} tag={tag} onBranchChange={setBranch} onTagChange={setTag} />
      </div>
      <div className="bg-white dark:bg-gray-900 rounded-lg border border-gray-200 dark:border-gray-800 overflow-hidden">
        <RunList limit={50} branch={branch || undefined} tag={tag || undefined} showPagination showCheckboxes />
      </div>
    </div>
  );
}
