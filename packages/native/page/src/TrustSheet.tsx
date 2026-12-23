import type { RefusedCertificate } from "@page/app";
import Button from "@web/components/Button/Button";
import { Modal } from "@web/components/Modal/Modal";
import { Notice } from "@web/components/Notice/Notice";
import { formatDate } from "@web/library/format";
import type { FC, ReactNode } from "react";

const Row: FC<{ label: string; children: ReactNode }> = ({ label, children }) => (
  <div className="flex justify-between gap-6 border-t border-line py-2.5 sm:justify-start">
    <dt className="shrink-0 text-muted sm:w-28">{label}</dt>
    <dd className="min-w-0 break-words max-sm:text-right">{children}</dd>
  </div>
);

/** Four lines of eight bytes, which are easier to compare than one long one. */
const lines = (fingerprint: string) => fingerprint.match(/.{1,24}/g) ?? [];

type TrustSheetProps = {
  certificate: RefusedCertificate;
  onTrust: () => void;
  onDecline: () => void;
};

export const TrustSheet: FC<TrustSheetProps> = ({ certificate, onTrust, onDecline }) => {
  const { host, issuedBy, validUntil, fingerprint, isServer, isChanged, isOutOfDate } = certificate;
  return (
    <Modal
      title={isOutOfDate ? "This Certificate Is Out of Date" : "Trust This Certificate?"}
      onClose={onDecline}
      footer={
        <>
          <Button variant="secondary" onClick={onDecline}>
            Cancel
          </Button>
          {!isOutOfDate && <Button onClick={onTrust}>Trust</Button>}
        </>
      }
    >
      <div className="flex flex-col gap-4">
        {isChanged && !isOutOfDate && (
          <Notice tone="warning">
            This is not the certificate you trusted before. Go on only if you know that it was
            replaced.
          </Notice>
        )}
        {!isServer && <p>Your Inkspace server also uses the address {host}.</p>}
        <p>
          {isOutOfDate
            ? "Inkspace cannot trust it. Renew it on the server, or check the date of this device."
            : "This device doesn't know who issued it. Check that the fingerprint matches the one on your server. Inkspace keeps checking it on every connection."}
        </p>
        <dl>
          <Row label="Server">{host}</Row>
          <Row label="Issued By">{issuedBy}</Row>
          <Row label="Valid Until">{formatDate(new Date(validUntil * 1000).toISOString())}</Row>
          <Row label="SHA-256">
            <span className="font-mono text-xs leading-5">
              {lines(fingerprint).map((line) => (
                <span key={line} className="block">
                  {line}
                </span>
              ))}
            </span>
          </Row>
        </dl>
      </div>
    </Modal>
  );
};
