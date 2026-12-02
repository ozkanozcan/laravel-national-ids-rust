# Sources

Every identifier is implemented from its published algorithm. The doc comment of each module carries
the same reference. `python-stdnum` (LGPL) was used only as a behavioral reference: its results were
compared on random inputs and test vectors to find disagreements, no code was copied.

"Fetched" means the page was read while writing this crate. Everything else is cited from the
authority's name and URL and was not re-fetched, so treat the URL as a pointer, not a verified quote.

| Kind | Rule implemented | Reference |
| --- | --- | --- |
| TR TCKN | 11 digits, two check digits | NVI KPS, <https://tckimlik.nvi.gov.tr/>; <https://tr.wikipedia.org/wiki/T.C._kimlik_numarası> |
| TR VKN | 10 digits, GİB algorithm | <https://www.gib.gov.tr/>; <https://tr.wikipedia.org/wiki/Vergi_kimlik_numarası> |
| BR CPF | mod 11, two digits | Receita Federal, <https://www.gov.br/receitafederal/pt-br/assuntos/orientacao-tributaria/cadastros/cpf> |
| BR CNPJ | mod 11, alphanumeric from July 2026, value = ASCII - 48 | Receita Federal (fetched): <https://www.gov.br/receitafederal/pt-br/acesso-a-informacao/acoes-e-programas/programas-e-atividades/cnpj-alfanumerico>, Instrução Normativa RFB 2.229/2024. The page confirms the format, the July 2026 start and that numeric CNPJs stay valid; the ASCII - 48 check digit rule and the `12ABC34501DE35` example come from the Receita's calculation guide linked there. |
| ES DNI, NIE, CIF | mod 23 letter; CIF Luhn-like control | Interior, <https://www.interior.gob.es/opencms/es/servicios-al-ciudadano/tramites-y-gestiones/dni/calculo-del-digito-de-control-del-nif-nie/>; Orden EHA/451/2008. CIF accepts digit or letter control because sources disagree. |
| PT NIF | mod 11 | AT, <https://www.portaldasfinancas.gov.pt/> |
| IT Codice Fiscale | check letter, omocodia | Agenzia delle Entrate, <https://www.agenziaentrate.gov.it/portale/web/guest/schede/istanze/richiesta-ts_cf/informazioni-codificazione-pf>; DM 23-12-1976 |
| IT Partita IVA | Luhn, office code | DPR 605/1973 art. 35; office codes 001-100, 120, 121, 888, 999 as in python-stdnum |
| FR SIREN, SIRET | Luhn, La Poste exception | INSEE, <https://www.insee.fr/fr/metadonnees/definition/c1841> |
| FR NIR | key = 97 - n mod 97, Corsica 2A=19, 2B=18 | INSEE, <https://www.insee.fr/fr/metadonnees/definition/c1409> |
| DE Steuer-IdNr | ISO 7064 mod 11,10 plus digit pattern rules | BZSt, <https://www.bzst.de/DE/Privatpersonen/SteuerlicheIdentifikationsnummer/steuerlicheidentifikationsnummer_node.html>. The "no triple in a row" rule is stricter than python-stdnum. |
| NL BSN | 11-proef | RvIG, <https://www.rvig.nl/bsn> |
| BE national number | mod 97, century by prefixing 2 | IBZ, <https://www.ibz.rrn.fgov.be/> |
| PL PESEL, NIP | weighted mod 10 / mod 11 | <https://www.gov.pl/web/cyfryzacja/czym-jest-numer-pesel>; <https://www.podatki.gov.pl/> |
| SE personnummer | Luhn, coordination numbers | Skatteverket, <https://www.skatteverket.se/privat/folkbokforing/personnummer.4.3810a01c150939e893f18c29.html> |
| DK CPR | format and date only, by design | <https://www.cpr.dk/cpr-systemet/personnumre-uden-kontrolciffer-modulus-11-kontrol/> |
| FI henkilötunnus | mod 31, century signs incl. 2023 letters | DVV, <https://dvv.fi/en/personal-identity-code> |
| NO fødselsnummer | two mod 11 digits, D/H/FH numbers | Skatteetaten, <https://www.skatteetaten.no/en/person/foreign/are-you-a-resident-in-norway/national-identity-number/> |
| GB NINO, UTR | format only | HMRC NIM39110, <https://www.gov.uk/hmrc-internal-manuals/national-insurance-manual/nim39110>; UTR check is unofficial and informational only |
| US SSN | area/group/serial rules | SSA, <https://www.ssa.gov/employer/randomization.html> |
| US EIN | valid prefix list | IRS, <https://www.irs.gov/businesses/small-businesses-self-employed/how-eins-are-assigned-and-valid-ein-prefixes> |
| CA SIN | Luhn | ESDC, <https://www.canada.ca/en/employment-social-development/services/sin.html> |
| AU TFN | mod 11. The 9 digit weights match the worked example on Wikipedia (fetched). The 8 digit weights `10 7 8 4 6 3 5 1` are **unverified** (python-stdnum uses a different rule for 8 digits). | ATO, <https://www.ato.gov.au/> |
| AU ABN | mod 89 | ABR, <https://abr.business.gov.au/Help/AbnFormat> |
| IN PAN | format, holder type | Income Tax Department; check letter is not public |
| IN Aadhaar | Verhoeff | UIDAI, <https://uidai.gov.in/en/> |
| MX RFC | SAT mod 11 check character (optional strict mode) | SAT, <https://www.sat.gob.mx/aplicacion/29073/valida-la-clave-del-registro-federal-de-contribuyentes-(rfc)> |
| MX CURP | mod 10 check digit, states, sex H/M/X | RENAPO instructivo (DOF 2021), <https://www.gob.mx/segob/documentos/instructivo-normativo-para-la-asignacion-de-la-clave-unica-de-registro-de-poblacion> |
| CL RUT | mod 11 | SII, <https://www.sii.cl/> |
| AR CUIT | mod 11 (10 becomes 9), prefixes 20 23 24 27 30 33 34 50 51 55 | AFIP, <https://www.afip.gob.ar/> |
| ZA ID | Luhn, date, citizenship digit | Home Affairs / SARS, <https://www.sars.gov.za/> |

Known deliberate differences from python-stdnum: no clock is used, so dates in the future are not
rejected and two digit years stay ambiguous; Belgian numbers with an impossible day count as "day
unknown"; PT NIF rejects only the unused leading digits `0` and `4` (except `45`); DE Steuer-IdNr
rejects three identical digits in a row; MX CURP accepts sex `X`; Norwegian FH-numbers are accepted;
UK UTR is format only.
