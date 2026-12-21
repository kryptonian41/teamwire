const paths = {
  teams: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M17 4a4 4 0 0 1 0 7.5M22 21v-2a4 4 0 0 0-3-3.8",
  memory: "M3 6 12 2l9 4-9 4zM3 12l9 4 9-4M3 18l9 4 9-4",
  history: "M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v6l3 2",
  search: "M18 10.5a7.5 7.5 0 1 0-15 0 7.5 7.5 0 0 0 15 0M16 16l5 5",
  next: "m9 6 6 6-6 6",
};

export function Icon({ name }: { name: keyof typeof paths }) {
  return <svg aria-hidden="true" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d={paths[name]} /></svg>;
}

export function ListSearch({ label, value, onChange }: { label: string; value: string; onChange: (value: string) => void }) {
  return (
    <label className="list-search">
      <Icon name="search" />
      <input type="search" aria-label={label} placeholder={label} value={value} onChange={(e) => onChange(e.target.value)} />
    </label>
  );
}
