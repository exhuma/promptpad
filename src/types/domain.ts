/**
 * TS mirrors of the Rust model (`crates/promptpad-core/src/model.rs`).
 * Field names are deliberately left snake_case, matching serde's default
 * (no `rename_all`) on the Rust side, so there is exactly one spelling of
 * each field name to keep in sync rather than two.
 */

export interface Bucket {
  id: string;
  name: string;
  created_at: string;
  archived: boolean;
}

export interface Prompt {
  id: string;
  bucket_id: string;
  text: string;
  created_at: string;
  updated_at: string;
  position: number;
  archived: boolean;
  /** View state: the card shows only its title. */
  collapsed: boolean;
}
