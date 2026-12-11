import { createFileRoute } from "@tanstack/react-router";
import { HomeView } from "~/components/home/HomeView";

/** Home view: the dashboard. */
export const Route = createFileRoute("/")({
  component: HomeView,
});
