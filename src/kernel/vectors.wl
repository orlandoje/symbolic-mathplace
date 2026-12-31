(* Vectors and matrices. The app calls mpPlus, mpTimes, mpDivide, mpPower, mpDot, mpCross
   and mpAbs where a value may be one. A value vector is a list; a symbolic one is mpVec[code].
   What stays symbolic is mpVec, mpList (components beside symbolic vectors), mpOuter
   (a cross product), mpInner (a dot product) and mpMagnitude (a length). *)
mpFail[code_] := Throw[{"error", code}, "mp"];
(* A one-column matrix is a vector. *)
mpFlat[x_] := If[MatrixQ[x] && Length[x] > 1 && Length[First[x]] == 1, Flatten[x, 1], x];
mpSymbolicQ[_mpVec | _mpList | _mpOuter] := True;
mpSymbolicQ[x : (_Plus | _Times)] := AnyTrue[List @@ x, mpSymbolicQ];
mpSymbolicQ[_] := False;
mpScalarQ[x_] := ! ListQ[x] && ! mpSymbolicQ[x];
mpVectorQ[x_] := VectorQ[x] || mpSymbolicQ[x];

(* A vector as a sum of {coefficient, atom}. *)
mpTerms[0] := {};
mpTerms[x_List] := {{1, mpList[x]}};
mpTerms[x : (_mpVec | _mpList | _mpOuter)] := {{1, x}};
mpTerms[x_Plus] := Join @@ (mpTerms /@ List @@ x);
mpTerms[x_Times] := Module[{vectors, factor},
  vectors = Select[List @@ x, mpSymbolicQ];
  If[Length[vectors] =!= 1, mpFail["SideBySide"]];
  factor = Times @@ Select[List @@ x, ! mpSymbolicQ[#] &];
  {factor #1, #2} & @@@ mpTerms[First[vectors]]];
mpTerms[_] := mpFail["NumberAndVector"];
mpCombine[terms_] := Module[{lists, rest},
  lists = Cases[terms, {c_, mpList[l_]} :> c l];
  rest = DeleteCases[terms, {_, _mpList}];
  If[! SameQ @@ (Length /@ lists), mpFail["VectorSizes"]];
  Total[Times @@@ rest] + If[lists === {}, 0, mpList[Total[lists]]]];

mpPlus[args__] := Module[{values, arrays},
  values = mpFlat /@ {args};
  If[AnyTrue[values, mpSymbolicQ],
    If[AnyTrue[values, MatrixQ], mpFail["Unsupported"]];
    mpCombine[Join @@ (mpTerms /@ values)],
    arrays = Select[values, ListQ];
    If[arrays === {}, Plus @@ values,
      If[AnyTrue[values, ! ListQ[#] && # =!= 0 &], mpFail["NumberAndVector"]];
      If[! SameQ @@ (Dimensions /@ arrays), mpFail["VectorSizes"]];
      Total[arrays]]]];

mpMultiply[x_?mpScalarQ, y_] := x y;
mpMultiply[x_, y_?mpScalarQ] := x y;
mpMultiply[x_?MatrixQ, y_?MatrixQ] :=
  If[Length[First[x]] == Length[y], x . y, mpFail["ProductSizes"]];
mpMultiply[x_?MatrixQ, y_?VectorQ] := Module[{product},
  If[Length[First[x]] =!= Length[y], mpFail["ProductSizes"]];
  product = x . y;
  If[Length[product] == 1, First[product], product]];
(* A column times a row. *)
mpMultiply[x_?VectorQ, y_?MatrixQ] :=
  If[Length[y] == 1, Outer[Times, x, First[y]], mpFail["ProductSizes"]];
mpMultiply[x_?mpVectorQ, y_?mpVectorQ] := mpFail["SideBySide"];
mpMultiply[_, _] := mpFail["Unsupported"];

mpTimes[args__] := Module[{values, scalars, others, product},
  values = mpFlat /@ {args};
  scalars = Times @@ Select[values, mpScalarQ];
  others = Select[values, ! mpScalarQ[#] &];
  If[others === {}, Return[scalars, Module]];
  product = Fold[mpMultiply, First[others], Rest[others]];
  If[mpSymbolicQ[product],
    mpCombine[{scalars #1, #2} & @@@ mpTerms[product]],
    scalars product]];

mpDivide[x_, y_] := Which[
  ! mpScalarQ[mpFlat[y]], mpFail["DivideByVector"],
  mpScalarQ[x], Divide[x, y],
  True, mpTimes[x, Power[y, -1]]];

mpPower[x_, n_] := Module[{base = mpFlat[x]},
  Which[
    ! mpScalarQ[n], mpFail["Unsupported"],
    MatrixQ[base],
      If[SameQ @@ Dimensions[base], MatrixPower[base, n], mpFail["ProductSizes"]],
    mpScalarQ[base], Power[base, n],
    True, mpFail["VectorPower"]]];

mpAtomDot[mpList[x_], mpList[y_]] :=
  If[Length[x] == Length[y], x . y, mpFail["VectorSizes"]];
mpAtomDot[u_, u_] := mpMagnitude[u]^2;
mpAtomDot[u_, v_] := mpInner @@ Sort[{u, v}];
mpDot[x_, y_] := Module[{a = mpFlat[x], b = mpFlat[y]},
  Which[
    (a === 0 && (b === 0 || mpVectorQ[b])) || (b === 0 && mpVectorQ[a]), 0,
    VectorQ[a] && VectorQ[b],
      If[Length[a] == Length[b], a . b, mpFail["VectorSizes"]],
    mpVectorQ[a] && mpVectorQ[b],
      Total[Flatten[Outer[#1[[1]] #2[[1]] mpAtomDot[#1[[2]], #2[[2]]] &,
        mpTerms[a], mpTerms[b], 1]]],
    True, mpFail["NeedsVectors"]]];

(* `*` with a matrix about: a dot product of two vectors, otherwise multiplication. *)
mpStar[x_, y_] := If[mpVectorQ[mpFlat[x]] && mpVectorQ[mpFlat[y]], mpDot[x, y], mpTimes[x, y]];

(* A cross product of two atoms as terms: none when they are the same. *)
mpThree[x_] := If[VectorQ[x] && Length[x] =!= 3, mpFail["CrossNeedsThree"]];
mpAtomCross[u_, u_] := {};
mpAtomCross[mpList[x_], mpList[y_]] := (mpThree[x]; mpThree[y]; {{1, mpList[Cross[x, y]]}});
mpAtomCross[u_, v_] := If[OrderedQ[{u, v}], {{1, mpOuter[u, v]}}, {{-1, mpOuter[v, u]}}];
(* Every set of components in a vector must be three. *)
mpThrees[x_] := Cases[mpTerms[x], {_, mpList[l_]} :> mpThree[l]];
mpCross[x_, y_] := Module[{a = mpFlat[x], b = mpFlat[y]},
  Which[
    (a === 0 && (b === 0 || mpVectorQ[b])) || (b === 0 && mpVectorQ[a]),
      mpThrees[a]; mpThrees[b]; 0,
    ! (mpVectorQ[a] && mpVectorQ[b]), mpFail["NeedsVectors"],
    True,
      mpThrees[a]; mpThrees[b];
      If[VectorQ[a] && VectorQ[b], Cross[a, b],
        mpCombine[Join @@ Flatten[Outer[
          Function[{s, t},
            {s[[1]] t[[1]] #1, #2} & @@@ mpAtomCross[s[[2]], t[[2]]]],
          mpTerms[a], mpTerms[b], 1], 1]]]]];

(* Roots and functions take no symbolic vector. *)
mpNumber[x_] := If[mpSymbolicQ[x], mpFail["Unsupported"], x];

(* For an answer shown as text, without the names used here. *)
mpReadable[x_] := x /. {mpEither[a_, b_] :> {a, b}, mpVec[n_] :> vec[FromCharacterCode[n]], mpList[l_] :> l,
  mpInner -> dot, mpOuter -> cross, mpMagnitude -> Abs};

mpNorm[x_] := Sqrt[Total[Abs[x]^2]];
mpAbs[x_] := Module[{a = mpFlat[x], terms},
  Which[
    VectorQ[a], mpNorm[a],
    MatrixQ[a], mpFail["Unsupported"],
    ! mpSymbolicQ[a], Abs[a],
    True,
      terms = mpTerms[a];
      Which[
        Length[terms] =!= 1, mpMagnitude[a],
        MatchQ[terms[[1, 2]], _mpList], mpNorm[terms[[1, 1]] terms[[1, 2, 1]]],
        True, Abs[terms[[1, 1]]] mpMagnitude[terms[[1, 2]]]]]];

mpVec /: MakeBoxes[mpVec[n_Integer], _] :=
  OverscriptBox[FromCharacterCode[n], "\[RightVector]"];
mpList /: MakeBoxes[mpList[l_List], f_] :=
  RowBox[{"(", RowBox[Riffle[(MakeBoxes[#, f] &) /@ l, ","]], ")"}];
mpInner /: MakeBoxes[mpInner[a_, b_], f_] := MakeBoxes[CenterDot[a, b], f];
mpOuter /: MakeBoxes[mpOuter[a_, b_], f_] := MakeBoxes[Cross[a, b], f];
mpMagnitude /: MakeBoxes[mpMagnitude[x_], f_] := MakeBoxes[Abs[x], f];
