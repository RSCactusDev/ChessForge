import { ArrowLeft } from "lucide-react";
import type { ReactNode } from "react";
import { Link } from "react-router";
import { buttonVariants } from "@/components/ui/button";
import { cn } from "@/lib/utils";

/** The "back" link at the top of a page, a filled button, like the main actions, so it's easy to find. */
export function BackLink({ to, children }: { to: string; children: ReactNode }) {
  return (
    <Link to={to} className={cn(buttonVariants({ size: "sm" }), "w-fit max-w-full justify-start")}>
      <ArrowLeft aria-hidden />
      <span className="truncate">{children}</span>
    </Link>
  );
}
