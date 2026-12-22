import "@web/components/Suspense/loading.css";

const RULES = [28, 44, 60];

/** A page is being written. */
export function AppLoading({ label = "Opening Inkspace" }: { label?: string }) {
  return (
    <div role="status" className="app-loading">
      <svg aria-hidden="true" className="app-loading-art" viewBox="0 0 120 80">
        <rect className="art-panel" x={24} y={4} width={72} height={72} rx={6} />
        {RULES.map((y) => (
          <rect key={y} className="art-line" x={34} y={y} width={52} height={1.5} />
        ))}
        <path
          className="art-draw"
          pathLength={1}
          d="M35 25c4-14 9-13 7-3s4 4 7-2 4 7 8 1 5-6 6 0 5 1 8-3 4 5 14 2"
        />
        <path
          className="art-draw"
          pathLength={1}
          style={{ animationDelay: `${0.8}s` }}
          d="M35 41c3-9 7-8 6-1s5 1 8-3 4 6 8 0 5 5 9 1 6 1 10 0"
        />
        <path
          className="art-draw"
          pathLength={1}
          style={{ animationDelay: `${1.6}s` }}
          d="M35 57c4-12 8-9 6-1s5 1 8-3 3 4 8 1"
        />
      </svg>
      {label}
    </div>
  );
}
