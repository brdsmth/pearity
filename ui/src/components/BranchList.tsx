import { Link } from 'react-router-dom';
import { BranchInfo } from '../api/client';
import { truncateHash } from '../utils/format';

interface Props {
  items: BranchInfo[];
  type: 'branch' | 'tag' | 'promotion';
}

export default function BranchList({ items, type }: Props) {
  if (items.length === 0) {
    return <p className="text-sm text-gray-400 py-4">No {type}s yet.</p>;
  }

  return (
    <table className="w-full text-sm">
      <thead>
        <tr className="border-b border-gray-200 dark:border-gray-800 text-xs text-gray-500 uppercase tracking-wide">
          <th className="py-2 px-3 text-left">{type === 'promotion' ? 'Stage' : type === 'branch' ? 'Branch' : 'Tag'}</th>
          <th className="py-2 px-3 text-left">Run</th>
        </tr>
      </thead>
      <tbody>
        {items.map(item => (
          <tr key={item.name} className="border-b border-gray-100 dark:border-gray-900 hover:bg-gray-50 dark:hover:bg-gray-900/50">
            <td className="py-2 px-3 font-mono text-sm">{item.name}</td>
            <td className="py-2 px-3">
              {item.run_id ? (
                <Link
                  to={`/runs/${item.run_id}`}
                  className="font-mono text-blue-600 dark:text-blue-400 hover:underline"
                  title={item.run_id}
                >
                  {truncateHash(item.run_id)}
                </Link>
              ) : (
                <span className="text-gray-400">—</span>
              )}
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
