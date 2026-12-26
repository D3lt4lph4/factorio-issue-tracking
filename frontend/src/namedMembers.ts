// Every closed list is declared the same way: a type with the values, and a constant of the same name with their names. Code writes `FactoryFlow.Down`, never "down".

/** `up_to_twice` is named `UpToTwice`. */
type MemberName<Member extends string> = Member extends `${infer FirstWord}_${infer OtherWords}` ? `${Capitalize<FirstWord>}${MemberName<OtherWords>}` : Capitalize<Member>;

/** Exactly one name per value of the list: it does not compile when a value is missing, is not in the list, or has another name than its own. */
export type NamedMembers<ClosedList extends string> = { readonly [Member in ClosedList as MemberName<Member>]: Member };
