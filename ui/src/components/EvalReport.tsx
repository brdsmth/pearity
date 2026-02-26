import { EvalReport as EvalReportType } from '../api/client';

interface Props { report: EvalReportType; }

export default function EvalReport({ report }: Props) {
  const allPassed = report.passed;
  return (
    <div className="space-y-4">
      <div className="flex items-center gap-3">
        <span className={`text-lg font-bold ${allPassed ? 'text-green-600 dark:text-green-400' : 'text-red-600 dark:text-red-400'}`}>
          {allPassed ? '✅ All evals passed' : `❌ ${report.failed_count} eval${report.failed_count !== 1 ? 's' : ''} failed`}
        </span>
        <span className="text-sm text-gray-500">{report.passed_count}/{report.total} passed</span>
      </div>
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-gray-200 dark:border-gray-800 text-xs text-gray-500 uppercase tracking-wide">
            <th className="py-2 px-3 text-left">Eval</th>
            <th className="py-2 px-3 text-center">Result</th>
            <th className="py-2 px-3 text-left">Details</th>
          </tr>
        </thead>
        <tbody>
          {report.results.map((r, i) => (
            <tr key={i} className="border-b border-gray-100 dark:border-gray-900">
              <td className="py-2 px-3 font-medium text-gray-700 dark:text-gray-300">{r.name}</td>
              <td className="py-2 px-3 text-center">
                {r.passed
                  ? <span className="text-green-600 dark:text-green-400">✅ Pass</span>
                  : <span className="text-red-600 dark:text-red-400">❌ Fail</span>
                }
              </td>
              <td className="py-2 px-3 text-gray-500 dark:text-gray-400 text-xs">{r.details}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
