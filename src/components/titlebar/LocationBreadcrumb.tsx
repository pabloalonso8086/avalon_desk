import { useMatchRoute } from "@tanstack/react-router";
import { useCurrentLocation } from "~/components/main-view/CurrentLocationProvider";
import { useTranslation } from "~/i18n";
import { BreadcrumbSegment } from "./BreadcrumbSegment";

/**
 * Center of the title bar, only in a project view: what is being viewed, as
 * "project / epic / macro / task" with the real names. Each part selects that level.
 */
export function LocationBreadcrumb() {
  const t = useTranslation("locationBreadcrumb");
  const location = useCurrentLocation();
  const matchRoute = useMatchRoute();
  const match = matchRoute({ to: "/projects/$projectId" });
  // The location of another project can still be published while this one loads.
  if (!match || !location || String(location.projectId) !== match.projectId) return null;

  const { segments, select } = location;
  return (
    <nav className="location-breadcrumb" aria-label={t("label")}>
      <ol className="location-breadcrumb__list">
        <BreadcrumbSegment name={location.projectName} current={segments.length === 0} onClick={() => select(null)} />
        {segments.map((segment, index) => (
          <BreadcrumbSegment
            key={segment.key}
            type={segment.type}
            name={segment.name}
            current={index === segments.length - 1}
            onClick={() => select(segment.key)}
          />
        ))}
      </ol>
    </nav>
  );
}
