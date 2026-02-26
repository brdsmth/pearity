interface Props { className?: string; }
export function SkeletonLine({ className = '' }: Props) {
  return <div className={`animate-pulse bg-gray-200 dark:bg-gray-700 rounded ${className}`} />;
}
export function SkeletonTable({ rows = 5 }: { rows?: number }) {
  return (
    <div className="space-y-2 p-4">
      {Array.from({ length: rows }).map((_, i) => (
        <div key={i} className="flex gap-3">
          <SkeletonLine className="h-4 w-24" />
          <SkeletonLine className="h-4 w-16" />
          <SkeletonLine className="h-4 w-32" />
          <SkeletonLine className="h-4 w-12" />
        </div>
      ))}
    </div>
  );
}
