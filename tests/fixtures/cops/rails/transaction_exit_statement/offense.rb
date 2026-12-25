Record.transaction do
  return if user.active?
  ^^^^^^ Rails/TransactionExitStatement: Exit statement `return` is not allowed. Use `raise` (rollback) or `next` (commit).
  break if user.inactive?
  ^^^^^ Rails/TransactionExitStatement: Exit statement `break` is not allowed. Use `raise` (rollback) or `next` (commit).
end
User.with_lock do
  throw :abort if user.admin?
  ^^^^^ Rails/TransactionExitStatement: Exit statement `throw` is not allowed. Use `raise` (rollback) or `next` (commit).
end
