/** A headline number with its name. */
export function Tile({ label, value }: { label: string; value: string | number }) {
  return (
    <div className="grid min-w-32 gap-1 rounded-md border px-4 py-3">
      <dt className="text-muted-foreground text-sm">{label}</dt>
      <dd className="font-semibold text-2xl">{value}</dd>
    </div>
  );
}
