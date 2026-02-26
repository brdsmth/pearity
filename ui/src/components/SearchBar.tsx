interface Props {
  branch: string;
  tag: string;
  onBranchChange: (v: string) => void;
  onTagChange: (v: string) => void;
}

export default function SearchBar({ branch, tag, onBranchChange, onTagChange }: Props) {
  return (
    <div className="flex gap-2">
      <input
        type="text"
        value={branch}
        onChange={e => onBranchChange(e.target.value)}
        placeholder="Filter by branch..."
        className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded bg-white dark:bg-gray-900 focus:outline-none focus:ring-1 focus:ring-blue-500"
      />
      <input
        type="text"
        value={tag}
        onChange={e => onTagChange(e.target.value)}
        placeholder="Filter by tag..."
        className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded bg-white dark:bg-gray-900 focus:outline-none focus:ring-1 focus:ring-blue-500"
      />
    </div>
  );
}
