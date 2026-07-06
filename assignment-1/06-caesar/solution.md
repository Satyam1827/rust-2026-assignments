# Solution notes: Caesar cipher

## Approach

Traverse through the string and whenever a non alphabet is encounter just push to result
If it's alphabet then, add the shift (using mathematical mod) to character by converting them to u8 first then to char.
If the resulting char is alphabet then push it. Otherwise add 'A' or 'a' to the difference of the char and 'Z' or 'z', depending upon the case, to get the new char and push it.

## Edge cases handled


## Anything special

_Tricks, alternatives you considered, performance notes, etc._
