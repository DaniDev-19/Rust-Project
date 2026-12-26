import { useCallback, useEffect, useState } from "react";
import { snippetsApi } from "../api/snippets";
import type { Snippet, SnippetInput } from "../types/snippet";

export function useSnippets() {
  const [snippets, setSnippets] = useState<Snippet[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      setSnippets(await snippetsApi.list());
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const create = async (input: SnippetInput) => {
    const snippet = await snippetsApi.create(input);
    setSnippets((current) => [snippet, ...current]);
  };

  const update = async (id: string, input: SnippetInput) => {
    const snippet = await snippetsApi.update(id, input);
    setSnippets((current) =>
      current.map((item) => (item.id === id ? snippet : item)),
    );
  };

  const duplicate = async (id: string) => {
    const snippet = await snippetsApi.duplicate(id);
    setSnippets((current) => [snippet, ...current]);
  };

  const togglePinned = async (id: string) => {
    const snippet = await snippetsApi.togglePinned(id);
    setSnippets((current) =>
      current.map((item) => (item.id === id ? snippet : item)),
    );
  };

  const remove = async (id: string) => {
    await snippetsApi.remove(id);
    setSnippets((current) => current.filter((item) => item.id !== id));
  };

  return {
    snippets,
    loading,
    error,
    refresh,
    create,
    update,
    duplicate,
    togglePinned,
    remove,
  };
}
