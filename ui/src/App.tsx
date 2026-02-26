import { BrowserRouter, Routes, Route } from 'react-router-dom';
import Layout from './components/Layout';
import Dashboard from './pages/Dashboard';
import Runs from './pages/Runs';
import RunPage from './pages/RunPage';
import DiffPage from './pages/DiffPage';
import EvalsPage from './pages/EvalsPage';
import BranchesPage from './pages/BranchesPage';

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<Layout />}>
          <Route index element={<Dashboard />} />
          <Route path="runs" element={<Runs />} />
          <Route path="runs/:id" element={<RunPage />} />
          <Route path="diff" element={<DiffPage />} />
          <Route path="evals/:runId" element={<EvalsPage />} />
          <Route path="branches" element={<BranchesPage />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
