import { createFileRoute } from "@tanstack/react-router";
import { PersonalView } from "~/components/personal/PersonalView";

/** Personal view: the items of every project as a tree, their notes and a calendar of deadlines. */
export const Route = createFileRoute("/personal")({
  component: PersonalView,
});
