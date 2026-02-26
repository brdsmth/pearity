import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { api, hashStr } from '../api/client';
import { truncateHash } from '../utils/format';

export default function DiffSelector() {
  const [a, setA] = useState('');
  const [b, setB] = useState('');
  const navigate = useNavigate();

  const { data } = useQuery({
    queryKey: ['runs', undefined, undefined, 50, 0],
    queryFn: () => api.listRuns({ limit: 50 }),
  });
  const runs = data?.data ?? [];

  const go = () => {
    if (a && b) navigate(`/diff?a=${a}&b=${b}`);
  };

  return (
    <div className="flex items-center gap-2">
      <select
        value={a}
        onChange={e => setA(e.target.value)}
        className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded bg-white dark:bg-gray-900 font-mono focus:outline-none focus:ring-1 focus:ring-blue-500"
      >
        <option value="">Run A...</option>
        {runs.map(r => {
          const id = hashStr(r.id);
          return <option key={id} value={id}>{truncateHash(id)} {r.branch ? `(${r.branch})` : ''}</option>;
        })}
      </select>
      <span className="text-gray-400 text-sm">vs</span>
      <select
        value={b}
        onChange={e => setB(e.target.value)}
        className="px-3 py-1.5 text-sm border border-gray-200 dark:border-gray-700 rounded bg-white dark:bg-gray-900 font-mono focus:outline-none focus:ring-1 focus:ring-blue-500"
      >
        <option value="">Run B...</option>
        {runs.map(r => {
          const id = hashStr(r.id);
          return <option key={id} value={id}>{truncateHash(id)} {r.branch ? `(${r.branch})` : ''}</option>;
        })}
      </select>
      <button
        onClick={go}
        disabled={!a || !b || a === b}
        className="px-3 py-1.5 text-sm bg-blue-600 text-white rounded disabled:opacity-40 hover:bg-blue-700 transition-colors"
      >
        Compare
      </button>
    </div>
  );
}
