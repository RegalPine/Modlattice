/**
 * 应用外壳（B11 §1）：会话门禁 + hash 路由 + 九类页面分发。
 *
 * - 未连接（`disconnected`／`error`）时**只**渲染连接页，不渲染任何业务页面，
 *   避免「未认证却看到业务界面」的假象；
 * - 已连接时按 `routes.ts` 的九种 `PageType` 分发，导航与页面类型同源于 Rust 侧词表。
 */

import { useEffect, useState } from 'react';

import { SessionProvider, useSession } from './auth/SessionProvider';
import { Navigation } from './components/Navigation';
import { AssetDetail } from './pages/AssetDetail';
import { Assets } from './pages/Assets';
import { Comparison } from './pages/Comparison';
import { Connect } from './pages/Connect';
import { ExecutionPage } from './pages/Execution';
import { ModelEditor } from './pages/ModelEditor';
import { Monitor } from './pages/Monitor';
import { Overview } from './pages/Overview';
import { Review } from './pages/Review';
import { Settings } from './pages/Settings';
import { Traceability } from './pages/Traceability';
import { parseHash, resolvePage, toHash, type PageType } from './routes';

function renderPage(pageType: PageType, path: string, query: URLSearchParams) {
  switch (pageType) {
    case 'overview':
      return <Overview path={path} query={query} />;
    case 'list':
      return <Assets path={path} query={query} />;
    case 'detail':
      return path === '/governance/traceability' ? (
        <Traceability path={path} query={query} />
      ) : (
        <AssetDetail path={path} query={query} />
      );
    case 'editor':
      return <ModelEditor path={path} query={query} />;
    case 'review':
      return <Review path={path} query={query} />;
    case 'execution':
      return <ExecutionPage path={path} query={query} />;
    case 'monitor':
      return <Monitor path={path} query={query} />;
    case 'comparison':
      return <Comparison path={path} query={query} />;
    case 'settings':
      return <Settings path={path} query={query} />;
  }
}

function Workbench() {
  const { status } = useSession();
  const [route, setRoute] = useState(() => parseHash(window.location.hash));

  useEffect(() => {
    const onHashChange = () => setRoute(parseHash(window.location.hash));
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  if (status !== 'connected') {
    return (
      <main className="app-main">
        <Connect
          onConnected={(path) => {
            window.location.hash = toHash(path);
          }}
        />
      </main>
    );
  }

  return (
    <div className="app-shell">
      <Navigation currentPath={route.path} />
      <main className="app-main">
        {renderPage(resolvePage(route.path), route.path, route.query)}
      </main>
    </div>
  );
}

/** 应用根组件。 */
export function App() {
  return (
    <SessionProvider>
      <Workbench />
    </SessionProvider>
  );
}
