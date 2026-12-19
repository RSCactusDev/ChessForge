import {
  createColumnHelper,
  createSortedRowModel,
  rowSortingFeature,
  type SortingState,
  tableFeatures,
  useTable,
} from "@tanstack/react-table";
import { ArrowDown, ArrowUp, ArrowUpDown, Pencil, Trash2 } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { PlayerName } from "@/components/PlayerName";
import { Button } from "@/components/ui/button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { Player_Serialize as Player } from "@/lib/bindings";
import { ltCollator } from "@/lib/names";
import { compareNames, displayName } from "../lib";

const features = tableFeatures({
  rowSortingFeature,
  sortedRowModel: createSortedRowModel(),
});
const helper = createColumnHelper<typeof features, Player>();

/** Numbers without grouping: ratings, FIDE IDs and years read as plain digits. */
function plain(locale: string) {
  const format = new Intl.NumberFormat(locale, { useGrouping: false });
  return (n: number | null) => (n === null ? "" : format.format(n));
}

type Props = {
  players: Player[];
  locale: string;
  /** An extra column, e.g. the local rating, supplied by the page. */
  local?: {
    /** Unique per time control: the table caches cell values by column ID. */
    id: string;
    header: string;
    get: (p: Player) => number | null;
    /** A starting value (no local games yet): shown muted with this hint. */
    startHint?: (p: Player) => string | null;
  };
  onEdit: (player: Player) => void;
  onDelete: (player: Player) => void;
};

export function PlayersTable({ players, locale, local, onEdit, onDelete }: Props) {
  const { t } = useTranslation();
  const [sorting, setSorting] = useState<SortingState>([{ id: "name", desc: false }]);

  const columns = useMemo(() => {
    const number = plain(locale);
    const numeric = (id: string, header: string, get: (p: Player) => number | null) =>
      helper.accessor((p) => get(p) ?? undefined, {
        id,
        header,
        cell: (info) => number(info.getValue() ?? null),
        sortUndefined: "last",
        sortDescFirst: true,
      });
    return helper.columns([
      helper.accessor((p) => displayName(p), {
        id: "name",
        header: t("players.columns.name"),
        cell: (info) => <PlayerName player={info.row.original.details} />,
        sortFn: (a, b) => compareNames(a.original, b.original),
      }),
      numeric("fideId", t("players.columns.fideId"), (p) => p.details.fideId),
      numeric("standard", t("players.columns.standard"), (p) => p.details.ratings.standard),
      numeric("rapid", t("players.columns.rapid"), (p) => p.details.ratings.rapid),
      numeric("blitz", t("players.columns.blitz"), (p) => p.details.ratings.blitz),
      ...(local
        ? [
            helper.accessor((p) => local.get(p) ?? undefined, {
              id: local.id,
              header: local.header,
              cell: (info) => {
                const hint = local.startHint?.(info.row.original) ?? null;
                const value = number(info.getValue() ?? null);
                return hint === null ? (
                  value
                ) : (
                  <span className="text-muted-foreground italic" title={hint}>
                    {value}
                  </span>
                );
              },
              sortUndefined: "last",
              sortDescFirst: true,
            }),
          ]
        : []),
      helper.accessor((p) => p.details.city ?? "", {
        id: "city",
        header: t("players.columns.city"),
        sortFn: (a, b) =>
          ltCollator.compare(a.original.details.city ?? "", b.original.details.city ?? ""),
      }),
      helper.accessor((p) => p.details.club ?? "", {
        id: "club",
        header: t("players.columns.club"),
        sortFn: (a, b) =>
          ltCollator.compare(a.original.details.club ?? "", b.original.details.club ?? ""),
      }),
      numeric("birthYear", t("players.columns.birthYear"), (p) => p.details.birthYear),
      helper.display({
        id: "actions",
        enableSorting: false,
        header: () => <span className="sr-only">{t("players.columns.actions")}</span>,
        cell: ({ row }) => (
          <div className="flex justify-end gap-1">
            <Button
              variant="ghost"
              size="icon"
              aria-label={t("players.edit", { name: displayName(row.original) })}
              onClick={() => onEdit(row.original)}
            >
              <Pencil />
            </Button>
            <Button
              variant="ghost"
              size="icon"
              aria-label={t("players.delete", { name: displayName(row.original) })}
              onClick={() => onDelete(row.original)}
            >
              <Trash2 />
            </Button>
          </div>
        ),
      }),
    ]);
  }, [t, locale, local, onEdit, onDelete]);

  const table = useTable({
    features,
    columns,
    data: players,
    state: { sorting },
    onSortingChange: setSorting,
    getRowId: (p) => String(p.id),
  });

  return (
    <Table>
      <TableHeader>
        {table.getHeaderGroups().map((group) => (
          <TableRow key={group.id}>
            {group.headers.map((header) => {
              const sorted = header.column.getIsSorted();
              const Icon = sorted === "asc" ? ArrowUp : sorted === "desc" ? ArrowDown : ArrowUpDown;
              return (
                <TableHead
                  key={header.id}
                  aria-sort={
                    sorted === "asc" ? "ascending" : sorted === "desc" ? "descending" : undefined
                  }
                >
                  {header.column.getCanSort() ? (
                    <button
                      type="button"
                      className="inline-flex items-center gap-1 hover:text-foreground"
                      onClick={header.column.getToggleSortingHandler()}
                    >
                      <table.FlexRender header={header} />
                      <Icon className="size-3.5 opacity-60" aria-hidden />
                    </button>
                  ) : (
                    <table.FlexRender header={header} />
                  )}
                </TableHead>
              );
            })}
          </TableRow>
        ))}
      </TableHeader>
      <TableBody>
        {table.getRowModel().rows.map((row) => (
          <TableRow key={row.id}>
            {row.getAllCells().map((cell) => (
              <TableCell key={cell.id}>
                <table.FlexRender cell={cell} />
              </TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
