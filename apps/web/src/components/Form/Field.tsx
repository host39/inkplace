import { type FC, type InputHTMLAttributes, useId } from "react";

type FieldProps = {
  label: string;
  hint?: string;
  /** Text after the input, such as the extension of a file. */
  suffix?: string;
} & InputHTMLAttributes<HTMLInputElement>;

export const Field: FC<FieldProps> = ({ label, hint, suffix, ...input }) => {
  const id = useId();
  return (
    <div className="flex flex-col gap-1.5">
      <label htmlFor={id} className="text-xs font-medium text-muted">
        {label}
      </label>
      <div className="flex items-center gap-2">
        <input
          id={id}
          aria-describedby={hint ? `${id}-hint` : undefined}
          className="field-input"
          {...input}
        />
        {suffix && <span className="text-muted">{suffix}</span>}
      </div>
      {hint && (
        <p id={`${id}-hint`} className="text-xs text-muted">
          {hint}
        </p>
      )}
    </div>
  );
};
