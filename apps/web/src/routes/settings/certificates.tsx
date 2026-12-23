import type { CertificateDto } from "@inkspace/contracts";
import { describeError } from "@web/api/client";
import { fetchCertificates } from "@web/api/routes/server";
import { LineIcon } from "@web/components/Icon/LineIcon";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { EmptyState } from "@web/components/Lists/EmptyState";
import { Notice } from "@web/components/Notice/Notice";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useRemote } from "@web/hooks/useRemote";
import { formatDate } from "@web/library/format";
import type { FC } from "react";

const issuedBy = ({ issuer, subject }: CertificateDto) =>
  issuer === subject ? "Self-Signed" : issuer;

const Expiry: FC<{ at: string }> = ({ at }) =>
  Date.parse(at) < Date.now() ? (
    <span className="text-danger">Expired {formatDate(at)}</span>
  ) : (
    formatDate(at)
  );

/** `4F:2A:91:C7:…:3B:E0`. The whole one is in its title. */
const Fingerprint: FC<{ value: string }> = ({ value }) => (
  <span className="font-mono text-xs text-muted" title={value}>
    {`${value.slice(0, 11)}:…:${value.slice(-5)}`}
  </span>
);

const Certificates: FC<{ certificates: CertificateDto[] }> = ({ certificates }) => (
  <>
    <table
      className="w-full table-fixed border-collapse max-md:hidden"
      aria-label="Trusted Certificates"
    >
      <thead>
        <tr className="border-b border-line">
          <th className="table-head">Server</th>
          <th className="table-head">Issued By</th>
          <th className="table-head w-56">Fingerprint (SHA-256)</th>
          <th className="table-head w-40">Expires</th>
        </tr>
      </thead>
      <tbody>
        {certificates.map((certificate) => (
          <tr
            key={`${certificate.serverUrl}/${certificate.fingerprint}`}
            className="border-b border-line"
          >
            <td className="table-cell">
              <span className="flex items-center gap-2.5 font-medium">
                <LineIcon name="certificate" />
                <span className="truncate" title={certificate.serverUrl}>
                  {new URL(certificate.serverUrl).host}
                </span>
              </span>
            </td>
            <td className="table-cell truncate">{issuedBy(certificate)}</td>
            <td className="table-cell">
              <Fingerprint value={certificate.fingerprint} />
            </td>
            <td className="table-cell text-muted">
              <Expiry at={certificate.expiresAt} />
            </td>
          </tr>
        ))}
      </tbody>
    </table>
    <ul aria-label="Trusted Certificates" className="-mx-4 border-t border-line md:hidden">
      {certificates.map((certificate) => (
        <li
          key={`${certificate.serverUrl}/${certificate.fingerprint}`}
          className="flex gap-3 border-b border-line px-4 py-2.5"
        >
          <LineIcon name="certificate" className="mt-0.5 size-5" />
          <div className="min-w-0 text-xs text-muted">
            <div className="truncate text-[15px] font-medium text-ink">
              {new URL(certificate.serverUrl).host}
            </div>
            <div>
              {issuedBy(certificate)} · <Expiry at={certificate.expiresAt} />
            </div>
            <Fingerprint value={certificate.fingerprint} />
          </div>
        </li>
      ))}
    </ul>
  </>
);

/** The operator lists certificates next to the servers, so this only shows them. */
const CertificatesPage: FC = () => {
  const { data, error } = useRemote("certificates", fetchCertificates);
  return (
    <div className="flex flex-col gap-3.5">
      <PageTitle page="Trusted Certificates" />
      <div>
        <h1 className="page-heading max-md:hidden">Trusted Certificates</h1>
        <p className="mt-1 text-[13px] text-muted">
          Inkspace trusts each of these for its own server only. It still checks every connection
          and stops if a certificate changes. They are set with <code>ca_certificate</code> in{" "}
          <code>SOURCES_FILE</code>.
        </p>
      </div>
      {!!error && <Notice tone="error">{describeError(error)}</Notice>}
      {!data && !error && <DefaultLoading />}
      {data?.length === 0 && <EmptyState title="No Certificates Listed" />}
      {data && data.length > 0 && <Certificates certificates={data} />}
    </div>
  );
};

export default CertificatesPage;
