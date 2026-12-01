export type PactumFieldIssue = {
  field: string;
  code: string;
  reason: string;
};

export type PactumErrorBody = {
  code: string;
  reason: string;
  issues?: PactumFieldIssue[] | undefined;
};
