import type { Certificate } from "@page/app";
import Button from "@web/components/Button/Button";
import { formatDate } from "@web/library/format";
import type { FC } from "react";

type TrustedCertificatesProps = {
  certificates: Certificate[];
  onForget: (host: string) => void;
};

export const TrustedCertificates: FC<TrustedCertificatesProps> = ({ certificates, onForget }) => (
  <section className="mt-2">
    <h2 className="border-b border-line pb-2 text-[13px] font-semibold text-muted">
      Trusted Certificates
    </h2>
    <ul>
      {certificates.map(({ host, issuedBy, validUntil, fingerprint }) => (
        <li key={host} className="flex items-center gap-3 border-b border-line py-2.5">
          <div className="min-w-0 flex-1 text-xs text-muted">
            <div className="truncate text-sm font-medium text-ink">{host}</div>
            <div>
              {issuedBy} · {formatDate(new Date(validUntil * 1000).toISOString())}
            </div>
            <div className="truncate font-mono" title={fingerprint}>
              {fingerprint}
            </div>
          </div>
          <Button variant="secondary" aria-label={`Remove ${host}`} onClick={() => onForget(host)}>
            Remove
          </Button>
        </li>
      ))}
    </ul>
  </section>
);
