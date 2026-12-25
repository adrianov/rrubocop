value = if condition
  value
  ^^^^^ Style/RedundantSelfAssignmentBranch: Remove the self-assignment branch.
else
  compute
end

value = if condition
  compute
else
  value
  ^^^^^ Style/RedundantSelfAssignmentBranch: Remove the self-assignment branch.
end

value = condition ? value : compute
                    ^^^^^ Style/RedundantSelfAssignmentBranch: Remove the self-assignment branch.

value = condition ? compute : value
                              ^^^^^ Style/RedundantSelfAssignmentBranch: Remove the self-assignment branch.

value = unless condition
  compute
else
  value
  ^^^^^ Style/RedundantSelfAssignmentBranch: Remove the self-assignment branch.
end
