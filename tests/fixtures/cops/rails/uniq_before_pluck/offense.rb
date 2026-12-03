Album.pluck(:band_name).uniq
                        ^^^^ Rails/UniqBeforePluck: Use `distinct` before `pluck`.
