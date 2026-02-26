import { useState } from 'react';
import { Step } from '../api/client';
import CodeBlock from './CodeBlock';

interface Props { step: Step | null; }

export default function StepDetail({ step }: Props) {
  const [raw, setRaw] = useState(false);

  if (!step) {
    return (
      <div className="h-full flex items-center justify-center text-sm text-gray-400">
        Select a step to see details
      </div>
    );
  }

  return (
    <div className="p-4 space-y-4 overflow-auto h-full">
      <div className="flex items-center justify-between">
        <h3 className="font-medium text-gray-900 dark:text-white">{step.name}</h3>
        <div className="flex gap-2 text-xs">
          <button
            onClick={() => setRaw(false)}
            className={`px-2 py-1 rounded ${!raw ? 'bg-blue-100 dark:bg-blue-900/40 text-blue-700 dark:text-blue-300' : 'text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'}`}
          >Chat view</button>
          <button
            onClick={() => setRaw(true)}
            className={`px-2 py-1 rounded ${raw ? 'bg-blue-100 dark:bg-blue-900/40 text-blue-700 dark:text-blue-300' : 'text-gray-500 hover:text-gray-700 dark:hover:text-gray-300'}`}
          >Raw JSON</button>
        </div>
      </div>

      {step.model_call && (
        <div className="space-y-2">
          <div className="flex gap-3 text-xs text-gray-500">
            <span>Provider: <strong className="text-gray-700 dark:text-gray-300">{step.model_call.provider}</strong></span>
            <span>Model: <strong className="text-gray-700 dark:text-gray-300 font-mono">{step.model_call.model_id}</strong></span>
            <span>Tokens: <strong className="text-gray-700 dark:text-gray-300">{step.model_call.usage.prompt_tokens} in / {step.model_call.usage.completion_tokens} out</strong></span>
          </div>
        </div>
      )}

      {step.tool_call && (
        <div className="text-xs text-gray-500">
          Tool: <strong className="text-gray-700 dark:text-gray-300 font-mono">{step.tool_call.tool_name}</strong>
          {' '}<span>({step.tool_call.duration_ms}ms)</span>
        </div>
      )}

      <CodeBlock
        code={JSON.stringify(step, null, 2)}
        language="json"
        maxHeight="500px"
      />

      <div className="text-xs text-gray-400 font-mono">
        hash: <span title={step.id}>{step.id.slice(0, 16)}…</span>
      </div>
    </div>
  );
}
