import notFoundIllustration from "@web/assets/images/page-not-found.svg";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import type { FC } from "react";
import { Link } from "react-router-dom";

const NotFoundPage: FC = () => (
  <CenteredPage>
    <PageTitle page="Page Not Found" />
    <img src={notFoundIllustration} alt="" className="mx-auto mb-6 h-48 w-auto" />
    <h1 className="page-heading">Page Not Found</h1>
    <Link to={path.home} className="mt-4 inline-block font-medium text-accent-ink hover:underline">
      Go to Home
    </Link>
  </CenteredPage>
);

export default NotFoundPage;
