# Merge fragments without silently resolving scalar or type conflicts.
def compose($left; $right; $path):
  if ($left | type) == "object" and ($right | type) == "object" then
    reduce ($right | keys_unsorted[]) as $key ($left;
      if has($key) then
        .[$key] = compose(.[$key]; $right[$key]; $path + [$key])
      else
        .[$key] = $right[$key]
      end
    )
  elif ($left | type) == "array" and ($right | type) == "array" then
    $left + $right
  else
    error("conflicting JSON fragments at /" + ($path | map(tostring) | join("/")))
  end;

reduce .[] as $fragment ({};
  if ($fragment | type) != "object" then
    error("JSON fragment must be an object")
  else
    compose(.; $fragment; [])
  end
)
