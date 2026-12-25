Post.left_joins(:author).where(authors: { id: nil })
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereMissing: Use `where.missing(:author)` instead of `left_joins(:author).where(authors: { id: nil })`.
Comment.left_outer_joins(:post).where(posts: { id: nil })
        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereMissing: Use `where.missing(:post)` instead of `left_outer_joins(:post).where(posts: { id: nil })`.
Post.left_joins(:author).where(authors: { id: nil }, title: 'x')
    ^^^^^^^^^^^^^^^^ Rails/WhereMissing: Use `where.missing(:author)` instead of `left_joins(:author).where(authors: { id: nil })`.
