import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { Marathon } from "@/lib/bindings";

/** The marathon list, in the order given (newest first). */
export function MarathonsTable({ marathons }: { marathons: Marathon[] }) {
  const { t } = useTranslation();
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>{t("marathons.columns.name")}</TableHead>
          <TableHead>{t("marathons.columns.scoring")}</TableHead>
          <TableHead className="text-right">{t("marathons.columns.stages")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {marathons.map((m) => (
          <TableRow key={m.id}>
            <TableCell className="font-medium">
              <Link to={`/marathons/${m.id}`} className="hover:underline">
                {m.settings.name}
              </Link>
            </TableCell>
            <TableCell>{t(`marathons.scoring.${m.settings.scoring}`)}</TableCell>
            <TableCell className="text-right tabular-nums">{m.stages.length}</TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
