export type Snippet = {
  id: string;
  title: string;
  content: string;
  tag: string | null;
  pinned: boolean;
  createdAt: number;
};

export type SnippetInput = {
  title: string;
  content: string;
  tag: string | null;
  pinned: boolean;
};
