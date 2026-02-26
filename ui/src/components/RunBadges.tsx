interface Props {
  branch?: string | null;
  tags?: string[];
  promoted?: string | null;
}

export default function RunBadges({ branch, tags = [], promoted }: Props) {
  return (
    <span className="flex flex-wrap gap-1 items-center">
      {branch && (
        <span className="px-1.5 py-0.5 text-xs rounded bg-blue-100 dark:bg-blue-900/40 text-blue-700 dark:text-blue-300 font-mono">
          {branch}
        </span>
      )}
      {tags.map(tag => (
        <span key={tag} className="px-1.5 py-0.5 text-xs rounded bg-purple-100 dark:bg-purple-900/40 text-purple-700 dark:text-purple-300">
          {tag}
        </span>
      ))}
      {promoted && (
        <span className="px-1.5 py-0.5 text-xs rounded bg-green-100 dark:bg-green-900/40 text-green-700 dark:text-green-300">
          ✓ {promoted}
        </span>
      )}
    </span>
  );
}
